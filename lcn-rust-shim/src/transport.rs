//! Pure-Rust outbound call transport for `PluginProxy`, backed by `logos_sdk::consumer::RouteSet`
//! (installed by `rln_module`'s adapter). Zero C FFI and zero `unsafe`.

use std::collections::BTreeMap;
use std::ffi::c_int;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use crate::LogosError;

/// The old SDK's teardown answer (`about_to_unload`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shutdown {
    Synchronous,
    Asynchronous,
}

/// Callback invoked once with an outbound call's result.
pub type ReplyCallback = Box<dyn FnOnce(Result<serde_json::Value, LogosError>) + Send + 'static>;

/// One-shot reply handle for an in-flight outbound call.
///
/// Completing it delivers the result to the caller's callback (at most once). If
/// [`shutdown_transport`] runs first, all pending handles are completed immediately with
/// [`LogosError::ChannelClosed`], and a later [`PendingReply::complete`] becomes a no-op.
pub struct PendingReply {
    ticket: u64,
}

impl PendingReply {
    pub fn complete(self, result: Result<serde_json::Value, LogosError>) {
        let cb = {
            let mut st = state();
            st.pending.remove(&self.ticket)
        };
        if let Some(f) = cb {
            f(result);
        }
    }
}

/// Pure-Rust outbound transport installed by the module adapter over `logos_sdk::consumer::RouteSet`.
///
/// Arguments: `(target_module, method, args, timeout_ms, reply)`.
pub type TransportFn = Arc<
    dyn Fn(&str, &str, &serde_json::Value, Option<u64>, PendingReply) + Send + Sync + 'static,
>;

struct State {
    transport: Option<TransportFn>,
    closed: bool,
    pending: BTreeMap<u64, ReplyCallback>,
}

static NEXT_TICKET: AtomicU64 = AtomicU64::new(1);

fn state() -> MutexGuard<'static, State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        Mutex::new(State { transport: None, closed: false, pending: BTreeMap::new() })
    })
    .lock()
    .unwrap_or_else(|e| e.into_inner())
}

/// Installs the pure-Rust `logos_sdk::consumer::RouteSet` transport for outbound `PluginProxy` calls.
pub fn install_transport(transport: TransportFn) {
    let mut st = state();
    st.transport = Some(transport);
    st.closed = false;
}

/// Marks the transport closed and fails every in-flight outbound call immediately with
/// [`LogosError::ChannelClosed`] so waiting crate threads wake promptly during teardown.
pub fn shutdown_transport() {
    let drained: Vec<ReplyCallback> = {
        let mut st = state();
        st.closed = true;
        st.transport = None;
        std::mem::take(&mut st.pending).into_values().collect()
    };
    for cb in drained {
        cb(Err(LogosError::ChannelClosed));
    }
}

/// Validates a per-call timeout (`1 ms ..= c_int::MAX ms`), matching logos-rust-sdk 0.3.0.
fn timeout_ms(timeout: Duration) -> Result<u64, LogosError> {
    let ms = timeout.as_millis();
    if ms == 0 {
        return Err(LogosError::InvalidTimeout {
            timeout,
            reason: "shorter than 1ms; millisecond resolution cannot express it".to_string(),
        });
    }
    if ms > c_int::MAX as u128 {
        return Err(LogosError::InvalidTimeout {
            timeout,
            reason: format!(
                "longer than maximum of {}ms (~24.8 days); refused rather than clamped",
                c_int::MAX
            ),
        });
    }
    Ok(ms as u64)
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

/// A handle on another module. Binds to the installed `logos-sdk` route transport at each call.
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
        self.call_inner(method, args, None, callback)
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
        self.call_inner(method, args, Some(ms), callback)
    }

    fn call_inner<F>(
        &self,
        method: &str,
        args: &serde_json::Value,
        timeout_ms: Option<u64>,
        callback: F,
    ) where
        F: FnOnce(Result<serde_json::Value, LogosError>) + Send + 'static,
    {
        enum Action {
            Dispatch(TransportFn, u64),
            Immediate(ReplyCallback, LogosError),
        }
        let action = {
            let mut st = state();
            if st.closed {
                Action::Immediate(Box::new(callback), LogosError::ChannelClosed)
            } else if let Some(t) = st.transport.clone() {
                let ticket = NEXT_TICKET.fetch_add(1, Ordering::Relaxed);
                st.pending.insert(ticket, Box::new(callback));
                Action::Dispatch(t, ticket)
            } else {
                Action::Immediate(
                    Box::new(callback),
                    LogosError::Other(format!(
                        "Failed to create protocol client for {}",
                        self.plugin_name
                    )),
                )
            }
        };
        match action {
            Action::Dispatch(t, ticket) => {
                t(&self.plugin_name, method, args, timeout_ms, PendingReply { ticket });
            }
            Action::Immediate(cb, err) => cb(Err(err)),
        }
    }
}
