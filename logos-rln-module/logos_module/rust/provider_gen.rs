// rln_module's provider scaffold, hand-written for the Logos Core kit (plan §3.2; DECISIONS
// G539). The Nix build copies it to rust-lib/generated/provider_gen.rs, the path the crate's
// src/lib.rs includes, so the crate is unchanged.
//
// It keeps the names, signatures and reply bytes that logos-lidl-gen 102f8677 (the root
// `logos-rust-sdk` node of logos-rln-module's flake.lock at d9f8b3d5) emits for
// liblogos_rln_module.lidl with `--provider --concurrency multi`, for every item the crate
// uses: `LOGOS_MODULE_NAME`, `RustModuleContext`, `context()`,
// `emit_membership_state_changed`, the `LiblogosRlnModule` trait (multi: `&self`,
// Send + Sync + 'static), `install::<T>()`, the dispatch and its argument checks, and the
// typed client for liblogos_lez_rln_module. Its C surface is the kit's (`lcn_provider_*`)
// instead of `logos_module_*`, and calls run on the scaffold's own lanes.
//
// Included by src/lib.rs inside `mod generated` (warnings, clippy and unsafe_code allowed there).

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, Once};
use std::time::{Duration, Instant};

/// This module's own name, from the LIDL contract.
pub const LOGOS_MODULE_NAME: &str = "liblogos_rln_module";
const LOGOS_MODULE_VERSION: &str = "0.12.0";

// -- context ------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct RustModuleContext {
    pub module_path: String,
    pub instance_id: String,
    pub instance_persistence_path: String,
}

static CONTEXT: Mutex<Option<RustModuleContext>> = Mutex::new(None);

pub fn context() -> Option<RustModuleContext> {
    CONTEXT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

// -- the call census (N-5d.7b; DECISIONS G656) [IMPL] ---------------------------------
//
// Counts at the scaffold's points, by method: `entered` (the crate's one entry,
// `dispatch_impl`), `dropped` (a lane job dropped at the close), `posted_out` and `refused_out`
// (`scaffold_call`), `event_posted` and `event_dropped` (the emitter). The module reads them
// once, after `lcn_provider_shutdown`, and writes them in its destroy line. Names and counts
// only; a method the dispatch does not know is counted as "?".

static CENSUS: Mutex<std::collections::BTreeMap<String, std::collections::BTreeMap<String, u64>>> =
    Mutex::new(std::collections::BTreeMap::new());

fn tally(point: &str, key: &str) {
    let mut c = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
    *c.entry(point.to_string()).or_default().entry(key.to_string()).or_insert(0) += 1;
}

/// The dispatch's method names, for `entered`'s key.
const KNOWN: [&str; 19] = [
    "name",
    "version",
    "unlock_keystore",
    "lock_keystore",
    "register_membership",
    "get_membership_state",
    "get_memberships",
    "select_membership",
    "get_merkle_proof",
    "get_valid_roots",
    "generate_proof",
    "validate_proof",
    "get_epoch_quota",
    "get_registry_parameters",
    "provision_wallet_home",
    "unlock_keystore_auto",
    "remember_keystore_password",
    "start",
    "stop",
];

/// The census so far, as JSON `{point: {key: n}}`; null only when the text cannot be made.
/// Free with `lcn_provider_string_free`.
#[no_mangle]
pub extern "C" fn lcn_provider_counts() -> *mut c_char {
    let c = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
    let text = serde_json::to_string(&*c).unwrap_or_else(|_| "{}".into());
    CString::new(text).map(CString::into_raw).unwrap_or(std::ptr::null_mut())
}

// -- the trait --------------------------------------------------------------------

pub trait LiblogosRlnModule: Send + Sync + 'static {
    fn on_context_ready(&self, _ctx: &RustModuleContext) {}

    fn about_to_unload(&self) -> logos_rust_sdk::Shutdown {
        logos_rust_sdk::Shutdown::Synchronous
    }

    fn unlock_keystore(&self, password: String) -> String;
    fn lock_keystore(&self) -> String;
    fn register_membership(
        &self,
        registry_id: String,
        rln_identifier_hex: String,
        options_json: String,
    ) -> String;
    fn get_membership_state(&self, registry_id: String, rln_identifier_hex: String) -> String;
    fn get_memberships(&self, registry_id: String) -> String;
    fn select_membership(
        &self,
        registry_id: String,
        rln_identifier_hex: String,
        selector_json: String,
    ) -> String;
    fn get_merkle_proof(&self, registry_id: String, leaf_index: i64) -> String;
    fn get_valid_roots(&self, registry_id: String) -> String;
    fn generate_proof(
        &self,
        registry_id: String,
        rln_identifier_hex: String,
        signal_hex: String,
        timestamp: String,
    ) -> Result<serde_json::Value, String>;
    fn validate_proof(
        &self,
        registry_id: String,
        rln_identifier_hex: String,
        signal_hex: String,
        timestamp: String,
        proof_json: String,
    ) -> Result<serde_json::Value, String>;
    fn get_epoch_quota(
        &self,
        registry_id: String,
        rln_identifier_hex: String,
        timestamp: String,
    ) -> Result<serde_json::Value, String>;
    fn get_registry_parameters(
        &self,
        registry_id: String,
        rln_identifier_hex: String,
    ) -> Result<serde_json::Value, String>;
    fn provision_wallet_home(&self, options_json: String) -> String;
    fn unlock_keystore_auto(&self) -> String;
    fn remember_keystore_password(&self) -> String;
    fn start(&self, config_json: String) -> Result<serde_json::Value, String>;
    fn stop(&self) -> Result<serde_json::Value, String>;
}

// -- instance + install -------------------------------------------------------------

type DispatchFn = fn(&str, &[serde_json::Value]) -> Option<serde_json::Value>;
type ReadyFn = fn(&RustModuleContext);
type UnloadFn = fn() -> c_int;

#[derive(Clone, Copy)]
struct Registered {
    dispatch: DispatchFn,
    ready: ReadyFn,
    unload: UnloadFn,
}

static REGISTERED: Mutex<Option<Registered>> = Mutex::new(None);
static INSTANCE: Mutex<Option<Arc<dyn std::any::Any + Send + Sync>>> = Mutex::new(None);

fn instance() -> Option<Arc<dyn std::any::Any + Send + Sync>> {
    INSTANCE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().cloned()
}

// The generator's reply encodings (rustgen_provider.rs `ret_to_json`).
fn tstr_reply(s: String) -> serde_json::Value {
    serde_json::Value::from(s)
}

fn result_reply(r: Result<serde_json::Value, String>) -> serde_json::Value {
    match r {
        Ok(v) => serde_json::json!({"success": true, "value": v, "error": null}),
        Err(e) => serde_json::json!({"success": false, "value": null, "error": e}),
    }
}

macro_rules! arity {
    ($args:ident, $n:expr) => {
        if $args.len() != $n {
            return Some(logos_rust_sdk::args::invalid_args(LOGOS_MODULE_NAME, $n, $args.len()));
        }
    };
}

macro_rules! arg {
    (tstr, $args:ident, $i:expr) => {
        match logos_rust_sdk::args::as_string($args, $i) {
            Ok(v) => v,
            Err(e) => return Some(logos_rust_sdk::args::dispatch_failed(LOGOS_MODULE_NAME, &e)),
        }
    };
    (int, $args:ident, $i:expr) => {
        match logos_rust_sdk::args::as_i64($args, $i) {
            Ok(v) => v,
            Err(e) => return Some(logos_rust_sdk::args::dispatch_failed(LOGOS_MODULE_NAME, &e)),
        }
    };
}

pub fn install<T: LiblogosRlnModule + Default>() {
    fn dispatch_impl<T: LiblogosRlnModule + Default>(
        method: &str,
        args: &[serde_json::Value],
    ) -> Option<serde_json::Value> {
        // The Arc is cloned out and the lock released before the handler runs (multi).
        let inst = instance()?;
        let imp: &T = inst.downcast_ref::<T>()?;
        tally("entered", if KNOWN.contains(&method) { method } else { "?" });
        match method {
            "name" => {
                arity!(args, 0);
                Some(tstr_reply(LOGOS_MODULE_NAME.to_string()))
            }
            "version" => {
                arity!(args, 0);
                Some(tstr_reply(LOGOS_MODULE_VERSION.to_string()))
            }
            "unlock_keystore" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(tstr_reply(imp.unlock_keystore(a0)))
            }
            "lock_keystore" => {
                arity!(args, 0);
                Some(tstr_reply(imp.lock_keystore()))
            }
            "register_membership" => {
                arity!(args, 3);
                let (a0, a1, a2) = (arg!(tstr, args, 0), arg!(tstr, args, 1), arg!(tstr, args, 2));
                Some(tstr_reply(imp.register_membership(a0, a1, a2)))
            }
            "get_membership_state" => {
                arity!(args, 2);
                let (a0, a1) = (arg!(tstr, args, 0), arg!(tstr, args, 1));
                Some(tstr_reply(imp.get_membership_state(a0, a1)))
            }
            "get_memberships" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(tstr_reply(imp.get_memberships(a0)))
            }
            "select_membership" => {
                arity!(args, 3);
                let (a0, a1, a2) = (arg!(tstr, args, 0), arg!(tstr, args, 1), arg!(tstr, args, 2));
                Some(tstr_reply(imp.select_membership(a0, a1, a2)))
            }
            "get_merkle_proof" => {
                arity!(args, 2);
                let (a0, a1) = (arg!(tstr, args, 0), arg!(int, args, 1));
                Some(tstr_reply(imp.get_merkle_proof(a0, a1)))
            }
            "get_valid_roots" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(tstr_reply(imp.get_valid_roots(a0)))
            }
            "generate_proof" => {
                arity!(args, 4);
                let (a0, a1, a2, a3) = (
                    arg!(tstr, args, 0),
                    arg!(tstr, args, 1),
                    arg!(tstr, args, 2),
                    arg!(tstr, args, 3),
                );
                Some(result_reply(imp.generate_proof(a0, a1, a2, a3)))
            }
            "validate_proof" => {
                arity!(args, 5);
                let (a0, a1, a2, a3, a4) = (
                    arg!(tstr, args, 0),
                    arg!(tstr, args, 1),
                    arg!(tstr, args, 2),
                    arg!(tstr, args, 3),
                    arg!(tstr, args, 4),
                );
                Some(result_reply(imp.validate_proof(a0, a1, a2, a3, a4)))
            }
            "get_epoch_quota" => {
                arity!(args, 3);
                let (a0, a1, a2) = (arg!(tstr, args, 0), arg!(tstr, args, 1), arg!(tstr, args, 2));
                Some(result_reply(imp.get_epoch_quota(a0, a1, a2)))
            }
            "get_registry_parameters" => {
                arity!(args, 2);
                let (a0, a1) = (arg!(tstr, args, 0), arg!(tstr, args, 1));
                Some(result_reply(imp.get_registry_parameters(a0, a1)))
            }
            "provision_wallet_home" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(tstr_reply(imp.provision_wallet_home(a0)))
            }
            "unlock_keystore_auto" => {
                arity!(args, 0);
                Some(tstr_reply(imp.unlock_keystore_auto()))
            }
            "remember_keystore_password" => {
                arity!(args, 0);
                Some(tstr_reply(imp.remember_keystore_password()))
            }
            "start" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(result_reply(imp.start(a0)))
            }
            "stop" => {
                arity!(args, 0);
                Some(result_reply(imp.stop()))
            }
            _ => None,
        }
    }
    fn ready_impl<T: LiblogosRlnModule + Default>(ctx: &RustModuleContext) {
        if let Some(inst) = instance() {
            if let Some(imp) = inst.downcast_ref::<T>() {
                imp.on_context_ready(ctx);
            }
        }
    }
    fn unload_impl<T: LiblogosRlnModule + Default>() -> c_int {
        match instance()
            .as_ref()
            .and_then(|i| i.downcast_ref::<T>())
            .map(|imp| imp.about_to_unload())
        {
            Some(logos_rust_sdk::Shutdown::Asynchronous) => 1,
            _ => 0,
        }
    }
    {
        let mut inst = INSTANCE.lock().unwrap_or_else(|e| e.into_inner());
        if inst.is_none() {
            *inst = Some(Arc::new(T::default()));
        }
    }
    *REGISTERED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Registered {
        dispatch: dispatch_impl::<T>,
        ready: ready_impl::<T>,
        unload: unload_impl::<T>,
    });
}

mod __logos_install_hook {
    extern "Rust" {
        // Defined by the crate (src/lib.rs): `install::<LogosRlnModuleImpl>()`.
        pub(super) fn logos_module_install();
    }
}

fn ensure_installed() -> Option<Registered> {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| unsafe { __logos_install_hook::logos_module_install() });
    *REGISTERED.lock().unwrap_or_else(|e| e.into_inner())
}

// -- posting to the module thread ---------------------------------------------------------
//
// A reply, an event and an outbound call go to the module thread through the kit's
// `lcn_kit_post` (G440): the scaffold allocates the block with the C allocator and posts it
// with the instance's poster value and one of the kit's callbacks, all given at `_init` and
// kept here (G420: the poster's, never memory the instance owns). The callback owns the block,
// zeroes and frees it with the C allocator's `free`. No Nim code runs on a scaffold thread.

/// `void lcn_kit_post(void *poster, void (*fn)(void *), void *payload)`.
pub type PostFn = unsafe extern "C" fn(
    poster: *mut c_void,
    callback: unsafe extern "C" fn(*mut c_void),
    payload: *mut c_void,
);
pub type PostCallback = unsafe extern "C" fn(*mut c_void);

/// A posted block; `len` bytes and a NUL follow. Each kind has its own callback:
/// - a reply: `ticket` the call's; `status` 0 with the reply's JSON, 1 for no such method, 2
///   for a reply too long to carry;
/// - an event: the positional arguments' JSON array;
/// - an outbound call: `ticket` the shim's; `status` its timeout in milliseconds (0: the
///   route's default); the text `{"a":<arguments' JSON text>,"m":<method>,"t":<target>}`.
#[repr(C)]
pub struct LcnReply {
    pub ticket: u64,
    pub status: u32,
    pub len: u32,
    pub bytes: [u8; 0],
}

extern "C" {
    fn malloc(size: usize) -> *mut c_void;
}

#[derive(Clone, Copy)]
struct Poster {
    post: PostFn,
    poster: usize,
    reply: PostCallback,
    event: PostCallback,
    outbound: PostCallback,
}

static POSTER: Mutex<Option<Poster>> = Mutex::new(None);
/// Set by `_destroy`, never cleared: nothing is posted after it.
static CLOSED: AtomicBool = AtomicBool::new(false);

/// Whether the block was posted: false with no poster, or once `_destroy` has begun.
fn post_block(callback: PostCallback, ticket: u64, status: u32, text: &str) -> bool {
    let Some(p) = *POSTER.lock().unwrap_or_else(|e| e.into_inner()) else { return false };
    if CLOSED.load(Ordering::SeqCst) {
        return false;
    }
    let size = std::mem::size_of::<LcnReply>() + text.len() + 1;
    let node = unsafe { malloc(size) } as *mut LcnReply;
    if node.is_null() {
        eprintln!("lcn provider scaffold: out of memory for a post; aborting");
        std::process::abort();
    }
    unsafe {
        (*node).ticket = ticket;
        (*node).status = status;
        (*node).len = text.len() as u32;
        let dst = (node as *mut u8).add(std::mem::size_of::<LcnReply>());
        std::ptr::copy_nonoverlapping(text.as_ptr(), dst, text.len());
        *dst.add(text.len()) = 0;
        (p.post)(p.poster as *mut c_void, callback, node as *mut c_void);
    }
    true
}

fn post_reply(ticket: u64, reply: Option<String>) {
    let reply_cb = POSTER.lock().unwrap_or_else(|e| e.into_inner()).map(|p| p.reply);
    let Some(cb) = reply_cb else { return };
    match reply {
        // Replies beyond u32 are cut to an empty text of status 2: the kit answers `too_large`.
        Some(s) if s.len() >= u32::MAX as usize => post_block(cb, ticket, 2, ""),
        Some(s) => post_block(cb, ticket, 0, &s),
        None => post_block(cb, ticket, 1, ""),
    };
}

// -- events ---------------------------------------------------------------------------------

/// Typed emitter for the `membership_state_changed` event. Called on whatever thread the crate
/// emits from (its poller, a handler); the event is posted to the module thread, which
/// publishes it. An event after `_destroy` is dropped.
pub fn emit_membership_state_changed(
    registry_id: &str,
    rln_identifier: &str,
    membership_hash: &str,
    state: &str,
    previous: &str,
) {
    let payload = serde_json::Value::Array(vec![
        serde_json::Value::from(registry_id),
        serde_json::Value::from(rln_identifier),
        serde_json::Value::from(membership_hash),
        serde_json::Value::from(state),
        serde_json::Value::from(previous),
    ]);
    let event_cb = POSTER.lock().unwrap_or_else(|e| e.into_inner()).map(|p| p.event);
    let posted = match event_cb {
        Some(cb) => {
            let text = payload.to_string();
            text.len() < u32::MAX as usize && post_block(cb, 0, 0, &text)
        }
        None => false,
    };
    tally(if posted { "event_posted" } else { "event_dropped" }, "membership_state_changed");
}

// -- outbound calls (rln -> lez_rln_module) -------------------------------------------------
//
// The scaffold is the shim's transport (plan §3.2, F8.3): the crate's typed client calls it on
// the crate's own thread, and it posts the call to the module thread, where the kit sends it
// over the instance's route with `invokeAsync` and answers it with `lcn_shim_reply`. The reply
// runs the crate's callback on the shim's one callback thread, never on the module thread.

/// The shim's `CallFn`: 0 when the call was posted; 1 once `_destroy` has begun, or with no
/// poster, so the shim answers the call itself.
unsafe extern "C" fn scaffold_call(
    _user_data: *mut c_void,
    target: *const c_char,
    method: *const c_char,
    args_json: *const c_char,
    timeout_ms: c_int,
    ticket: u64,
) -> c_int {
    let name = cstr(method);
    let refuse = |reason: &str| {
        tally("refused_out", &format!("{name}/{reason}"));
        1
    };
    let outbound = POSTER.lock().unwrap_or_else(|e| e.into_inner()).map(|p| p.outbound);
    let Some(cb) = outbound else { return refuse("no_poster") };
    if CLOSED.load(Ordering::SeqCst) {
        return refuse("closed");
    }
    let args = cstr(args_json);
    // The arguments' text as the shim encoded it, kept whole: `a` is a string holding it.
    let text = serde_json::json!({"a": args, "m": name, "t": cstr(target)}).to_string();
    if text.len() >= u32::MAX as usize {
        return refuse("too_long");
    }
    // A post the close stopped in between was not posted: the shim answers it (1).
    if !post_block(cb, ticket, timeout_ms.max(0) as u32, &text) {
        return refuse("closed");
    }
    tally("posted_out", &name);
    0
}

// -- lanes ------------------------------------------------------------------------------
//
// Every call runs on a scaffold thread, never on the kit's module thread: the crate's
// handlers block (proofs, Argon2id, registry reads of up to 70 s). `validate_proof` and
// `get_epoch_quota` have a lane of their own (F8.1), so a proof check is never queued behind a
// proof generation, an unlock or a registry read (L14: delivery gives a relay self-validation
// 15 s); it has more than one worker, so one stuck check does not stop every validation.
// Everything else shares the general lane's workers.

const FAST_LANE: [&str; 2] = ["validate_proof", "get_epoch_quota"];
/// The crate's methods that are not the contract's (plan §3.4): `_init` starts the module and
/// `_destroy` stops it, and a node provisions no UI wallet home.
const NOT_IN_CONTRACT: [&str; 3] = ["start", "stop", "provision_wallet_home"];

struct Job {
    method: String,
    args: Vec<serde_json::Value>,
    ticket: u64,
}

struct Lanes {
    fast: Sender<Job>,
    general: Sender<Job>,
    live: Arc<AtomicUsize>,
}

static LANES: Mutex<Option<Lanes>> = Mutex::new(None);
/// Set by the first `lcn_provider_init`, never cleared.
static STARTED: AtomicBool = AtomicBool::new(false);

fn lane_worker(rx: Arc<Mutex<Receiver<Job>>>, live: Arc<AtomicUsize>) {
    loop {
        let job = { rx.lock().unwrap_or_else(|e| e.into_inner()).recv() };
        let Ok(job) = job else { break };
        // A job still queued when `_destroy` closed the lanes is dropped, not run after it.
        if LANES.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
            let key = if KNOWN.contains(&job.method.as_str()) { job.method.as_str() } else { "?" };
            tally("dropped", key);
            continue;
        }
        let reply = logos_rust_sdk::run_or_abort("a provider handler", || {
            ensure_installed()
                .and_then(|r| (r.dispatch)(&job.method, &job.args))
                .map(|v| v.to_string())
        });
        // After `_destroy` the kit has gone: a late reply is dropped here. One that races it is
        // dropped by the kit's post gate (G440), its few bytes left to the process's end.
        if LANES.lock().unwrap_or_else(|e| e.into_inner()).is_some() {
            post_reply(job.ticket, reply);
        }
    }
    live.fetch_sub(1, Ordering::SeqCst);
}

fn spawn_lane(name: &str, workers: usize, live: &Arc<AtomicUsize>) -> Sender<Job> {
    let (tx, rx) = mpsc::channel::<Job>();
    let rx = Arc::new(Mutex::new(rx));
    for i in 0..workers {
        let (rx, live) = (Arc::clone(&rx), Arc::clone(live));
        live.fetch_add(1, Ordering::SeqCst);
        std::thread::Builder::new()
            .name(format!("lcn-{name}-{i}"))
            .spawn(move || logos_rust_sdk::run_or_abort("a lane worker", || lane_worker(rx, live)))
            .expect("spawn a lane worker");
    }
    tx
}

fn cstr(p: *const c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
}

/// `_init` (plan §3.8): stamp the context, install the crate, keep the poster and its three
/// callbacks, become the shim's transport, start the lanes, and run, on a scaffold thread, `on_context_ready` and then the
/// crate's `start(start_config_json)`, waited for at most `ready_timeout_ms` together. The
/// crate's `start` returns promptly: it moves its work to its own workers. Its reply (the
/// generator's result envelope) is written to `*start_reply`, freed with
/// `lcn_provider_string_free`.
///
/// Returns 0; 1 when the two had not returned by the deadline (the thread is left running and
/// `_init` must fail); 2 when an instance has already started in this process, running or
/// destroyed; 3 for a null poster, callback or `start_reply`.
///
/// One start per process [IMPL]: the crate's state is process-wide (its store slot, its
/// workers, its keychain backend), and a worker of a destroyed instance may still be inside a
/// handler, whose late reply must never reach another instance's kit. The Module Host runs one
/// instance per process (G111) and ends it with `_exit`.
#[no_mangle]
pub extern "C" fn lcn_provider_init(
    module_path: *const c_char,
    instance_id: *const c_char,
    persistence_path: *const c_char,
    post: Option<PostFn>,
    poster: *mut c_void,
    reply_callback: Option<PostCallback>,
    event_callback: Option<PostCallback>,
    outbound_callback: Option<PostCallback>,
    fast_workers: c_int,
    general_workers: c_int,
    ready_timeout_ms: c_int,
    start_config_json: *const c_char,
    start_reply: *mut *mut c_char,
) -> c_int {
    let (Some(post), Some(reply), Some(event), Some(outbound)) =
        (post, reply_callback, event_callback, outbound_callback)
    else {
        return 3;
    };
    if poster.is_null() || start_reply.is_null() {
        return 3;
    }
    unsafe { *start_reply = std::ptr::null_mut() };
    let mut lanes = LANES.lock().unwrap_or_else(|e| e.into_inner());
    if STARTED.swap(true, Ordering::SeqCst) {
        return 2;
    }
    let ctx = RustModuleContext {
        module_path: cstr(module_path),
        instance_id: cstr(instance_id),
        instance_persistence_path: cstr(persistence_path),
    };
    let config = cstr(start_config_json);
    *CONTEXT.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctx.clone());
    *POSTER.lock().unwrap_or_else(|e| e.into_inner()) =
        Some(Poster { post, poster: poster as usize, reply, event, outbound });
    logos_rust_sdk::lcn_shim_set_transport(Some(scaffold_call), std::ptr::null_mut());
    let live = Arc::new(AtomicUsize::new(0));
    *lanes = Some(Lanes {
        fast: spawn_lane("fast", fast_workers.max(1) as usize, &live),
        general: spawn_lane("general", general_workers.max(1) as usize, &live),
        live,
    });
    drop(lanes);
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::Builder::new()
        .name("lcn-ready".into())
        .spawn(move || {
            let started = logos_rust_sdk::run_or_abort("on_context_ready and start", || {
                let r = ensure_installed()?;
                (r.ready)(&ctx);
                (r.dispatch)("start", &[serde_json::Value::from(config)]).map(|v| v.to_string())
            });
            let _ = tx.send(started.unwrap_or_default());
        })
        .expect("spawn the ready thread");
    match rx.recv_timeout(Duration::from_millis(ready_timeout_ms.max(1) as u64)) {
        Ok(text) => {
            let c = CString::new(text).unwrap_or_default();
            unsafe { *start_reply = c.into_raw() };
            0
        }
        Err(_) => 1,
    }
}

/// Queue one call: `args_json` is the JSON array of its arguments. Returns 0; -1 when the lanes
/// are not running; -2 when `args_json` is not a JSON array; -3 for a method of the crate that
/// is not the contract's.
#[no_mangle]
pub extern "C" fn lcn_provider_dispatch(
    method: *const c_char,
    args_json: *const c_char,
    ticket: u64,
) -> c_int {
    let method = cstr(method);
    if NOT_IN_CONTRACT.contains(&method.as_str()) {
        return -3;
    }
    let args = match serde_json::from_str::<serde_json::Value>(&cstr(args_json)) {
        Ok(serde_json::Value::Array(a)) => a,
        _ => return -2,
    };
    let lanes = LANES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(l) = lanes.as_ref() else { return -1 };
    let lane = if FAST_LANE.contains(&method.as_str()) { &l.fast } else { &l.general };
    match lane.send(Job { method, args, ticket }) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

/// The generator's `logos_module_dispatch`, byte for byte: the reply's JSON text, or null for
/// an unknown method or a malformed argument list. Runs on the caller's thread. Free with
/// `lcn_provider_string_free`. For the implementation suites (the reply bytes).
#[no_mangle]
pub extern "C" fn lcn_provider_dispatch_sync(
    method: *const c_char,
    args_json: *const c_char,
) -> *mut c_char {
    if method.is_null() {
        return std::ptr::null_mut();
    }
    let method = cstr(method);
    let args: Vec<serde_json::Value> = if args_json.is_null() {
        Vec::new()
    } else {
        match serde_json::from_str::<serde_json::Value>(&cstr(args_json)) {
            Ok(serde_json::Value::Array(a)) => a,
            _ => return std::ptr::null_mut(),
        }
    };
    let Some(r) = ensure_installed() else { return std::ptr::null_mut() };
    match logos_rust_sdk::run_or_abort("a provider handler", || (r.dispatch)(&method, &args)) {
        Some(v) => CString::new(v.to_string()).map(CString::into_raw).unwrap_or(std::ptr::null_mut()),
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "C" fn lcn_provider_string_free(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)) };
    }
}

/// Which lane a method runs on: 1 the fast lane, 0 the general lane.
#[no_mangle]
pub extern "C" fn lcn_provider_lane(method: *const c_char) -> c_int {
    FAST_LANE.contains(&cstr(method).as_str()) as c_int
}

/// `_destroy` (plan §3.2, §3.8), in Fable's order [IMPL]:
/// 1. mark the scaffold closed and take the lanes, so a job still queued is dropped, not run,
///    and nothing is posted any more;
/// 2. fail every outbound call still waiting (the shim's `ChannelClosed`), so the crate's waits
///    return at once and refuse new calls;
/// 3. run the crate's `stop()`: its workers, no longer blocked on lez, wake and are joined
///    inside its 200 ms grace; one still in a read is detached;
/// 4. run `about_to_unload` (the crate keeps the trait's default) and close the lanes;
/// 5. wait for the lane workers at most `wait_ms`, counted from the close: a `stop()` that
///    spent its whole grace on a detached worker (the funding wait's 5 s sleep) must not leave
///    the idle lane workers unwaited.
/// A worker still inside a handler is left to the process's `_exit`; its reply is dropped.
/// Returns the number of lane workers still running at the deadline.
#[no_mangle]
pub extern "C" fn lcn_provider_shutdown(wait_ms: c_int) -> c_int {
    CLOSED.store(true, Ordering::SeqCst);
    let lanes = LANES.lock().unwrap_or_else(|e| e.into_inner()).take();
    let Some(lanes) = lanes else { return 0 };
    let _ = logos_rust_sdk::lcn_shim_shutdown(wait_ms);
    if let Some(r) = ensure_installed() {
        logos_rust_sdk::run_or_abort("stop", || (r.dispatch)("stop", &[]));
        logos_rust_sdk::run_or_abort("about_to_unload", || (r.unload)());
    }
    let live = Arc::clone(&lanes.live);
    drop(lanes); // closes both lanes: idle workers see a closed channel and exit
    let deadline = Instant::now() + Duration::from_millis(wait_ms.max(0) as u64);
    while live.load(Ordering::SeqCst) > 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(2));
    }
    live.load(Ordering::SeqCst) as c_int
}

// -- the dependency client (logos-lidl-gen's client for liblogos_lez_rln_module) ------------------

pub mod liblogos_lez_rln_module {
    use logos_rust_sdk::{LogosError, LogosModuleSDK, PluginProxy};

    pub struct LiblogosLezRlnModuleClient {
        proxy: PluginProxy,
    }

    macro_rules! tstr_method {
        ($name:ident, $wire:literal $(, $p:ident : $t:ty)*) => {
            pub fn $name<F>(&self $(, $p: $t)*, timeout: std::time::Duration, callback: F)
            where
                F: FnOnce(Result<String, LogosError>) + Send + 'static,
            {
                let args = serde_json::Value::Array(vec![$(serde_json::Value::from($p)),*]);
                self.proxy.call_json_async_with_timeout($wire, &args, timeout, move |result| {
                    callback(result.and_then(|value| Ok(value.as_str().unwrap_or_default().to_string())));
                });
            }
        };
    }

    impl LiblogosLezRlnModuleClient {
        pub fn new() -> Self {
            Self { proxy: LogosModuleSDK::new().plugin("liblogos_lez_rln_module") }
        }

        pub fn bind(module_name: &str) -> Self {
            Self { proxy: LogosModuleSDK::new().plugin(module_name) }
        }

        tstr_method!(register_member_async_with_timeout, "register_member",
            config_account_id: &str, payer_account_id: &str, id_commitment_hex: &str, rate_limit: i64);
        tstr_method!(get_membership_async_with_timeout, "get_membership",
            config_account_id: &str, id_commitment_hex: &str);
        tstr_method!(get_registry_bounds_async_with_timeout, "get_registry_bounds", config_account_id: &str);
        tstr_method!(get_merkle_proofs_async_with_timeout, "get_merkle_proofs",
            config_account_id: &str, leaf_indices_json: &str);
        tstr_method!(get_valid_roots_async_with_timeout, "get_valid_roots", rln_account_id_hex: &str);
        tstr_method!(wallet_status_async_with_timeout, "wallet_status");
        tstr_method!(get_native_balance_async_with_timeout, "get_native_balance", account_id: &str);
        tstr_method!(use_network_async_with_timeout, "use_network", reference: &str);
        tstr_method!(get_fee_state_async_with_timeout, "get_fee_state");
        tstr_method!(check_registry_async_with_timeout, "check_registry", config_account_id: &str);
    }
}
