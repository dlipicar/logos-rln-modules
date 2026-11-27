//! Outbound calls over the kit's transport, and their replies on the shim's callback thread.

use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::LogosError;

/// The SDK's teardown answer (`about_to_unload`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shutdown {
    Synchronous,
    Asynchronous,
}

/// The kit's outbound call: send `method(args_json)` to the module `target` over the instance's route,
/// bounded by `timeout_ms` (0: the route's default), and later call `lcn_shim_reply(ticket, ..)` exactly
/// once, from any thread. Returns 0 when the call was sent. Anything else means nothing was sent and no
/// reply will come; the shim then answers the caller itself (the SDK drops `lp_invoke_async`'s return
/// code, so a refused call there never completes).
pub type CallFn = unsafe extern "C" fn(
    user_data: *mut c_void,
    target: *const c_char,
    method: *const c_char,
    args_json: *const c_char,
    timeout_ms: c_int,
    ticket: u64,
) -> c_int;

type Callback = Box<dyn FnOnce(Result<serde_json::Value, LogosError>) + Send + 'static>;

struct Pending {
    callback: Callback,
    plugin: String,
    method: String,
}

enum Msg {
    Reply { ticket: u64, ok: c_int, raw: String },
    FailAll,
    Close,
}

struct State {
    transport: Option<(CallFn, usize)>,
    pending: HashMap<u64, Pending>,
    next_ticket: u64,
    closed: bool,
    tx: Option<Sender<Msg>>,
    thread: Option<JoinHandle<()>>,
}

fn state() -> MutexGuard<'static, State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        Mutex::new(State {
            transport: None,
            pending: HashMap::new(),
            next_ticket: 1,
            closed: false,
            tx: None,
            thread: None,
        })
    })
    .lock()
    .unwrap_or_else(|e| e.into_inner())
}

/// What a reply's `ok` says (`lcn_shim_reply`).
pub const REPLY_ERROR: c_int = 0;
pub const REPLY_OK: c_int = 1;
pub const REPLY_NO_CLIENT: c_int = 2;

/// The SDK's reply mapping (plugin.rs `async_call_trampoline`), unchanged, and a reply the kit
/// marks `REPLY_NO_CLIENT`: the SDK's no-client answer, `LogosError::Other` with its text
/// (`Failed to create protocol client for …`), which the crates match to drop and rebuild their
/// client (F8.4).
fn to_result(ok: c_int, raw: String, plugin: String, method: String) -> Result<serde_json::Value, LogosError> {
    if ok == REPLY_NO_CLIENT {
        return Err(LogosError::Other(raw));
    }
    if ok != REPLY_ERROR {
        let value = serde_json::from_str(&raw).unwrap_or(serde_json::Value::String(raw));
        match crate::args::as_dispatch_rejection(&value) {
            Some(message) => Err(LogosError::PluginCallFailed {
                plugin,
                method,
                message: message.to_string(),
            }),
            None => Ok(value),
        }
    } else {
        let message = serde_json::from_str::<serde_json::Value>(&raw)
            .ok()
            .and_then(|v| v.get("message").and_then(|m| m.as_str()).map(String::from))
            .unwrap_or(raw);
        Err(LogosError::PluginCallFailed { plugin, method, message })
    }
}

fn callback_loop(rx: Receiver<Msg>) {
    while let Ok(msg) = rx.recv() {
        match msg {
            Msg::Reply { ticket, ok, raw } => {
                // A reply for a ticket no longer pending (failed at shutdown) is dropped.
                let pending = state().pending.remove(&ticket);
                if let Some(p) = pending {
                    let result = to_result(ok, raw, p.plugin, p.method);
                    crate::run_or_abort("a reply callback", move || (p.callback)(result));
                }
            }
            Msg::FailAll => {
                let mut drained: Vec<(u64, Pending)> = state().pending.drain().collect();
                drained.sort_by_key(|(t, _)| *t);
                for (_, p) in drained {
                    crate::run_or_abort("a reply callback", move || (p.callback)(Err(LogosError::ChannelClosed)));
                }
            }
            Msg::Close => break,
        }
    }
}

/// Install (or, with a null `call`, remove) the kit's transport. Starts the callback thread.
#[no_mangle]
pub extern "C" fn lcn_shim_set_transport(call: Option<CallFn>, user_data: *mut c_void) {
    let mut st = state();
    st.transport = call.map(|c| (c, user_data as usize));
    if call.is_some() {
        st.closed = false;
        if st.tx.is_none() {
            let (tx, rx) = mpsc::channel();
            st.tx = Some(tx);
            st.thread = Some(
                std::thread::Builder::new()
                    .name("lcn-shim-callbacks".into())
                    .spawn(move || crate::run_or_abort("the callback thread", || callback_loop(rx)))
                    .expect("spawn the shim's callback thread"),
            );
        }
    }
}

/// A reply from the kit, on any thread: `ok` `REPLY_OK` (1) with the result's JSON; `REPLY_ERROR` (0)
/// with an error text or `{"message": ..}` object; or `REPLY_NO_CLIENT` (2) with the SDK's no-client
/// text, for a call the kit has no route for. Any other nonzero `ok` is read as `REPLY_OK`. Runs the
/// caller's callback on the shim's callback thread.
#[no_mangle]
pub extern "C" fn lcn_shim_reply(ticket: u64, ok: c_int, json: *const c_char) {
    let raw = if json.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(json) }.to_string_lossy().into_owned()
    };
    let tx = state().tx.clone();
    if let Some(tx) = tx {
        let _ = tx.send(Msg::Reply { ticket, ok, raw });
    }
}

/// Destroy: refuse new calls, fail every waiting call with `ChannelClosed` (on the callback thread), stop
/// that thread, and wait for it at most `wait_ms`. Returns the number of calls failed, or -1 when the
/// thread was still running at the deadline (it is then left to finish on its own).
#[no_mangle]
pub extern "C" fn lcn_shim_shutdown(wait_ms: c_int) -> c_int {
    let (tx, thread, waiting) = {
        let mut st = state();
        st.closed = true;
        st.transport = None;
        (st.tx.take(), st.thread.take(), st.pending.len() as c_int)
    };
    if let Some(tx) = tx {
        let _ = tx.send(Msg::FailAll);
        let _ = tx.send(Msg::Close);
    }
    if let Some(thread) = thread {
        let deadline = Instant::now() + Duration::from_millis(wait_ms.max(0) as u64);
        while !thread.is_finished() {
            if Instant::now() >= deadline {
                return -1;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let _ = thread.join();
    }
    waiting
}

/// The SDK's `TimeoutMs::from_duration`: 1 ms ..= c_int::MAX ms, refused outside it.
fn timeout_ms(timeout: Duration) -> Result<c_int, LogosError> {
    let ms = timeout.as_millis();
    if ms == 0 {
        return Err(LogosError::InvalidTimeout {
            timeout,
            reason: "shorter than 1ms; the lp_* ABI's millisecond resolution \
                     cannot express it, and rounding to 0 would select the \
                     protocol DEFAULT (20s) instead"
                .to_string(),
        });
    }
    if ms > c_int::MAX as u128 {
        return Err(LogosError::InvalidTimeout {
            timeout,
            reason: format!(
                "longer than the lp_* ABI's maximum of {}ms (~24.8 days); \
                 it is refused rather than clamped",
                c_int::MAX
            ),
        });
    }
    Ok(ms as c_int)
}

/// `LogosModuleSDK::new().plugin(name)`.
pub struct LogosModuleSDK;

impl LogosModuleSDK {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        LogosModuleSDK
    }

    pub fn plugin(&self, plugin_name: impl Into<String>) -> PluginProxy {
        PluginProxy { plugin_name: plugin_name.into() }
    }
}

/// A handle on another module. Unlike the SDK's, it binds to the transport at each call, so a proxy made
/// before the kit installed its transport works once it has.
pub struct PluginProxy {
    plugin_name: String,
}

impl PluginProxy {
    pub fn name(&self) -> &str {
        &self.plugin_name
    }

    pub fn call_json_async<F>(&self, method: &str, args: &serde_json::Value, callback: F)
    where
        F: FnOnce(Result<serde_json::Value, LogosError>) + Send + 'static,
    {
        self.call_inner(method, args, 0, callback)
    }

    pub fn call_json_async_with_timeout<F>(
        &self,
        method: &str,
        args: &serde_json::Value,
        timeout: Duration,
        callback: F,
    ) where
        F: FnOnce(Result<serde_json::Value, LogosError>) + Send + 'static,
    {
        let ms = match timeout_ms(timeout) {
            Ok(t) => t,
            Err(e) => return callback(Err(e)),
        };
        self.call_inner(method, args, ms, callback)
    }

    fn call_inner<F>(&self, method: &str, args: &serde_json::Value, timeout_ms: c_int, callback: F)
    where
        F: FnOnce(Result<serde_json::Value, LogosError>) + Send + 'static,
    {
        // Undispatchable calls are answered inline, in the SDK's order.
        let (closed, transport) = {
            let st = state();
            (st.closed, st.transport)
        };
        if closed {
            return callback(Err(LogosError::ChannelClosed));
        }
        let Some((call, user_data)) = transport else {
            return callback(Err(LogosError::Other(format!(
                "Failed to create protocol client for {}",
                self.plugin_name
            ))));
        };
        let target_c = match CString::new(self.plugin_name.as_str()) {
            Ok(c) => c,
            Err(e) => return callback(Err(LogosError::InvalidString(e))),
        };
        let method_c = match CString::new(method) {
            Ok(c) => c,
            Err(e) => return callback(Err(LogosError::InvalidString(e))),
        };
        let args_str = match serde_json::to_string(args) {
            Ok(s) => s,
            Err(e) => return callback(Err(LogosError::JsonError(e.to_string()))),
        };
        let args_c = match CString::new(args_str) {
            Ok(c) => c,
            Err(e) => return callback(Err(LogosError::InvalidString(e))),
        };
        // Registered before the send: the reply may arrive before `call` returns.
        let ticket = {
            let mut st = state();
            let ticket = st.next_ticket;
            st.next_ticket += 1;
            st.pending.insert(
                ticket,
                Pending {
                    callback: Box::new(callback),
                    plugin: self.plugin_name.clone(),
                    method: method.to_string(),
                },
            );
            ticket
        };
        let rc = unsafe {
            call(
                user_data as *mut c_void,
                target_c.as_ptr(),
                method_c.as_ptr(),
                args_c.as_ptr(),
                timeout_ms,
                ticket,
            )
        };
        if rc != 0 {
            let pending = state().pending.remove(&ticket);
            if let Some(p) = pending {
                (p.callback)(Err(LogosError::PluginCallFailed {
                    plugin: p.plugin,
                    method: p.method,
                    message: format!("the route refused the call (rc {rc})"),
                }));
            }
        }
    }
}
