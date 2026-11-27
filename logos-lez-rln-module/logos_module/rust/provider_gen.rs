// lez_rln_module's provider scaffold, hand-written for the Logos Core kit (plan §3.2; DECISIONS
// G539). The Nix build copies it to rust-lib/generated/provider_gen.rs, the path the crate's
// src/lib.rs includes, so the crate is unchanged.
//
// It keeps the names, signatures and reply bytes that logos-lidl-gen 102f8677 (the root
// `logos-rust-sdk` node of logos-lez-rln-module's flake.lock at d9f8b3d5) emits for
// liblogos_lez_rln_module.lidl with `--provider --concurrency multi`, for every item the crate
// uses: `RustModuleContext`, the `LiblogosLezRlnModule` trait (multi: `&self`,
// Send + Sync + 'static), `install::<T>()`, the dispatch and its argument checks. Its C
// surface is the kit's (`lcn_provider_*`) instead of `logos_module_*`, and calls run on the
// scaffold's own lanes. The contract has no events, and the crate makes no outbound calls.
//
// Included by src/lib.rs inside `mod generated` (warnings, clippy and unsafe_code allowed there).

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, Once};
use std::time::{Duration, Instant};

/// This module's own name, from the LIDL contract.
pub const LOGOS_MODULE_NAME: &str = "liblogos_lez_rln_module";
const LOGOS_MODULE_VERSION: &str = "5.1.0";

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
// `dispatch_impl`) and `dropped` (a lane job dropped at the close). The module reads them once,
// after `lcn_provider_shutdown`, and writes them in its destroy line. Names and counts only; a
// method the dispatch does not know is counted as "?".

static CENSUS: Mutex<std::collections::BTreeMap<String, std::collections::BTreeMap<String, u64>>> =
    Mutex::new(std::collections::BTreeMap::new());

fn tally(point: &str, key: &str) {
    let mut c = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
    *c.entry(point.to_string()).or_default().entry(key.to_string()).or_insert(0) += 1;
}

/// The dispatch's method names, for `entered`'s key.
const KNOWN: [&str; 12] = [
    "name",
    "version",
    "get_valid_roots",
    "get_merkle_proofs",
    "register_member",
    "get_native_balance",
    "get_membership",
    "get_registry_bounds",
    "wallet_status",
    "use_network",
    "get_fee_state",
    "check_registry",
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

pub trait LiblogosLezRlnModule: Send + Sync + 'static {
    fn on_context_ready(&self, _ctx: &RustModuleContext) {}

    fn about_to_unload(&self) -> logos_rust_sdk::Shutdown {
        logos_rust_sdk::Shutdown::Synchronous
    }

    fn get_valid_roots(&self, rln_account_id_hex: String) -> String;
    fn get_merkle_proofs(&self, config_account_id: String, leaf_indices_json: String) -> String;
    fn register_member(
        &self,
        config_account_id: String,
        payer_account_id: String,
        id_commitment_hex: String,
        rate_limit: i64,
    ) -> String;
    fn get_native_balance(&self, account_id: String) -> String;
    fn get_membership(&self, config_account_id: String, id_commitment_hex: String) -> String;
    fn get_registry_bounds(&self, config_account_id: String) -> String;
    fn wallet_status(&self) -> String;
    fn use_network(&self, reference: String) -> String;
    fn get_fee_state(&self) -> String;
    fn check_registry(&self, config_account_id: String) -> String;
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

// The generator's reply encoding for a `tstr` method (rustgen_provider.rs `ret_to_json`).
fn tstr_reply(s: String) -> serde_json::Value {
    serde_json::Value::from(s)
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

pub fn install<T: LiblogosLezRlnModule + Default>() {
    fn dispatch_impl<T: LiblogosLezRlnModule + Default>(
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
            "get_valid_roots" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(tstr_reply(imp.get_valid_roots(a0)))
            }
            "get_merkle_proofs" => {
                arity!(args, 2);
                let (a0, a1) = (arg!(tstr, args, 0), arg!(tstr, args, 1));
                Some(tstr_reply(imp.get_merkle_proofs(a0, a1)))
            }
            "register_member" => {
                arity!(args, 4);
                let (a0, a1, a2, a3) = (
                    arg!(tstr, args, 0),
                    arg!(tstr, args, 1),
                    arg!(tstr, args, 2),
                    arg!(int, args, 3),
                );
                Some(tstr_reply(imp.register_member(a0, a1, a2, a3)))
            }
            "get_native_balance" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(tstr_reply(imp.get_native_balance(a0)))
            }
            "get_membership" => {
                arity!(args, 2);
                let (a0, a1) = (arg!(tstr, args, 0), arg!(tstr, args, 1));
                Some(tstr_reply(imp.get_membership(a0, a1)))
            }
            "get_registry_bounds" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(tstr_reply(imp.get_registry_bounds(a0)))
            }
            "wallet_status" => {
                arity!(args, 0);
                Some(tstr_reply(imp.wallet_status()))
            }
            "use_network" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(tstr_reply(imp.use_network(a0)))
            }
            "get_fee_state" => {
                arity!(args, 0);
                Some(tstr_reply(imp.get_fee_state()))
            }
            "check_registry" => {
                arity!(args, 1);
                let a0 = arg!(tstr, args, 0);
                Some(tstr_reply(imp.check_registry(a0)))
            }
            _ => None,
        }
    }
    fn ready_impl<T: LiblogosLezRlnModule + Default>(ctx: &RustModuleContext) {
        if let Some(inst) = instance() {
            if let Some(imp) = inst.downcast_ref::<T>() {
                imp.on_context_ready(ctx);
            }
        }
    }
    fn unload_impl<T: LiblogosLezRlnModule + Default>() -> c_int {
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
        // Defined by the crate (src/lib.rs): `install::<LogosLezRlnModuleImpl>()`.
        pub(super) fn logos_module_install();
    }
}

fn ensure_installed() -> Option<Registered> {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| unsafe { __logos_install_hook::logos_module_install() });
    *REGISTERED.lock().unwrap_or_else(|e| e.into_inner())
}

// -- lanes ------------------------------------------------------------------------------
//
// Every call runs on a scaffold thread, never on the kit's module thread: the crate's handlers
// block (a chain read waits up to 30 s for the wallet, then reads the sequencer). [IMPL]
// `wallet_status` and `use_network`, which never touch the chain, have a lane of their own, so
// a readiness probe is never queued behind chain reads. Everything else shares the general
// lane's workers (the crate's concurrency is "multi").
//
// A reply goes back to the module thread through the kit's `lcn_kit_post` (G440): the scaffold
// allocates it with the C allocator and posts it with the instance's poster value and the
// kit's callback, all three given at `_init` and kept here (G420: the poster's, never memory
// the instance owns). No Nim code runs on a lane thread.

/// `void lcn_kit_post(void *poster, void (*fn)(void *), void *payload)`.
pub type PostFn = unsafe extern "C" fn(
    poster: *mut c_void,
    callback: unsafe extern "C" fn(*mut c_void),
    payload: *mut c_void,
);
pub type ReplyCallback = unsafe extern "C" fn(*mut c_void);

/// A reply as the kit's callback receives it, in C memory: `bytes` (`len` bytes and a NUL) is the
/// reply's JSON, absent (`status` 1) for a method the contract does not have. The callback owns
/// it, zeroes and frees it with the C allocator's `free`.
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

const FAST_LANE: [&str; 2] = ["wallet_status", "use_network"];

struct Job {
    method: String,
    args: Vec<serde_json::Value>,
    ticket: u64,
}

#[derive(Clone, Copy)]
struct Poster {
    post: PostFn,
    poster: usize,
    callback: ReplyCallback,
}

struct Lanes {
    fast: Sender<Job>,
    general: Sender<Job>,
    live: Arc<AtomicUsize>,
}

static LANES: Mutex<Option<Lanes>> = Mutex::new(None);
/// Set by the first `lcn_provider_init`, never cleared.
static STARTED: AtomicBool = AtomicBool::new(false);
static POSTER: Mutex<Option<Poster>> = Mutex::new(None);

fn post_reply(p: Poster, ticket: u64, reply: Option<String>) {
    let (status, text) = match reply {
        Some(s) => (0u32, s),
        None => (1u32, String::new()),
    };
    // Replies beyond u32 are cut to an empty text of status 2: the kit answers `too-large`.
    let (status, text) = if text.len() >= u32::MAX as usize { (2u32, String::new()) } else { (status, text) };
    let size = std::mem::size_of::<LcnReply>() + text.len() + 1;
    let node = unsafe { malloc(size) } as *mut LcnReply;
    if node.is_null() {
        eprintln!("lcn provider scaffold: out of memory for a reply; aborting");
        std::process::abort();
    }
    unsafe {
        (*node).ticket = ticket;
        (*node).status = status;
        (*node).len = text.len() as u32;
        let dst = (node as *mut u8).add(std::mem::size_of::<LcnReply>());
        std::ptr::copy_nonoverlapping(text.as_ptr(), dst, text.len());
        *dst.add(text.len()) = 0;
        (p.post)(p.poster as *mut c_void, p.callback, node as *mut c_void);
    }
}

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
        let open = LANES.lock().unwrap_or_else(|e| e.into_inner()).is_some();
        let poster = *POSTER.lock().unwrap_or_else(|e| e.into_inner());
        if let (true, Some(p)) = (open, poster) {
            post_reply(p, job.ticket, reply);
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

/// `_init`: stamp the context, install the crate, keep the poster, start the lanes, and run
/// `on_context_ready` on a scaffold thread, waited for at most `ready_timeout_ms`. Returns 0; 1
/// when `on_context_ready` had not returned by the deadline (the thread is left running and
/// `_init` must fail); 2 when an instance has already started in this process, running or
/// destroyed; 3 for a null poster or callback.
///
/// One start per process [IMPL]: the crate's state is process-wide and its bring-up runs once
/// (`BRINGUP_STARTED`, L8), and a worker of a destroyed instance may still be inside a handler,
/// whose late reply must never reach another instance's kit. The Module Host runs one instance
/// per process (G111) and ends it with `_exit`.
#[no_mangle]
pub extern "C" fn lcn_provider_init(
    module_path: *const c_char,
    instance_id: *const c_char,
    persistence_path: *const c_char,
    post: Option<PostFn>,
    poster: *mut c_void,
    callback: Option<ReplyCallback>,
    fast_workers: c_int,
    general_workers: c_int,
    ready_timeout_ms: c_int,
) -> c_int {
    let (Some(post), Some(callback)) = (post, callback) else { return 3 };
    if poster.is_null() {
        return 3;
    }
    let mut lanes = LANES.lock().unwrap_or_else(|e| e.into_inner());
    if STARTED.swap(true, Ordering::SeqCst) {
        return 2;
    }
    let ctx = RustModuleContext {
        module_path: cstr(module_path),
        instance_id: cstr(instance_id),
        instance_persistence_path: cstr(persistence_path),
    };
    *CONTEXT.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctx.clone());
    *POSTER.lock().unwrap_or_else(|e| e.into_inner()) =
        Some(Poster { post, poster: poster as usize, callback });
    let live = Arc::new(AtomicUsize::new(0));
    *lanes = Some(Lanes {
        fast: spawn_lane("fast", fast_workers.max(1) as usize, &live),
        general: spawn_lane("general", general_workers.max(1) as usize, &live),
        live,
    });
    drop(lanes);
    let (tx, rx) = mpsc::channel::<()>();
    std::thread::Builder::new()
        .name("lcn-ready".into())
        .spawn(move || {
            logos_rust_sdk::run_or_abort("on_context_ready", || {
                if let Some(r) = ensure_installed() {
                    (r.ready)(&ctx);
                }
            });
            let _ = tx.send(());
        })
        .expect("spawn the ready thread");
    match rx.recv_timeout(Duration::from_millis(ready_timeout_ms.max(1) as u64)) {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

/// Queue one call: `args_json` is the JSON array of its arguments. Returns 0; -1 when the lanes
/// are not running; -2 when `args_json` is not a JSON array.
#[no_mangle]
pub extern "C" fn lcn_provider_dispatch(
    method: *const c_char,
    args_json: *const c_char,
    ticket: u64,
) -> c_int {
    let method = cstr(method);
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

/// The generator's `logos_module_dispatch`, byte for byte: the reply's JSON text, or null for an
/// unknown method or a malformed argument list. Runs on the caller's thread. Free with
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

/// `_destroy` (plan §3.8): take the lanes, so a job still queued is dropped, not run; run
/// `about_to_unload` (the crate keeps the trait's default); close the lanes; mark the shim
/// closed (the crate makes no outbound calls, so nothing waits on it); and wait for the
/// workers at most `wait_ms`. A worker still inside a handler is left to the process's `_exit`;
/// its reply is dropped. The wallet's bring-up thread has no stop flag (L8) and is left too.
/// Returns the number of workers still running at the deadline.
#[no_mangle]
pub extern "C" fn lcn_provider_shutdown(wait_ms: c_int) -> c_int {
    let lanes = LANES.lock().unwrap_or_else(|e| e.into_inner()).take();
    let Some(lanes) = lanes else { return 0 };
    if let Some(r) = ensure_installed() {
        logos_rust_sdk::run_or_abort("about_to_unload", || (r.unload)());
    }
    let live = Arc::clone(&lanes.live);
    drop(lanes); // closes both lanes: idle workers see a closed channel and exit
    let deadline = Instant::now() + Duration::from_millis(wait_ms.max(0) as u64);
    let _ = logos_rust_sdk::lcn_shim_shutdown(0);
    while live.load(Ordering::SeqCst) > 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(2));
    }
    live.load(Ordering::SeqCst) as c_int
}
