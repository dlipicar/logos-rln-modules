//! One rln_module in this process, driven through its exports as a Module Host drives it. The
//! Runtime and lez_rln_module are this test: a script answers the module's outbound calls.
//! A process holds one instance for its lifetime (G111), so each suite is one test.
//!
//! On macOS a suite runs only as a Nix build user (DECISIONS G555): the crate's keychain backend
//! runs the real `/usr/bin/security`.

#![allow(dead_code)] // each suite uses some of it

#[rustfmt::skip]
#[allow(warnings)]
#[path = "../../src/generated/rln_module_types.rs"]
mod rln_module_types;

use logos_rln_module as _; // the exports below
use logos_sdk::abi::*;
use logos_sdk::cbor::{self, DecodeOptions, Value};
use logos_sdk::failure::ErrorCode;
use logos_sdk::runtime_control::logos::module_configuration::{
    ConfigurationInput, ConfigurationValue, SchemaCommitment,
};
use logos_sdk::runtime_control::logos::runtime::{
    ConsumerReference, ModuleInstanceAddress, ModuleInstanceId, ModuleName, ModuleProviderAddress,
    ModuleProviderId, RouteId, RuntimeInstanceId,
};
use logos_sdk::runtime_control::logos::runtime_control::{
    EstablishRouteResponse, RouteAccess, RouteRecord, RouteState,
};
use logos_sdk::typed::{to_cbor, BoundedBytes, BoundedText};
use rln_module_types::configuration::rln::{
    ConfigLog, ConfigLogLevel, ConfigRegistry, Configuration,
};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::{c_char, c_void, CStr, CString};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

extern "C" {
    fn logos_rln_module_MODULE_init(
        input: *const LogosModuleInitInput,
        out: *mut *mut LogosModuleContext,
    ) -> LogosResult;
    fn logos_rln_module_MODULE_destroy(module: *mut LogosModuleContext);
    fn logos_rln_module_MODULE_async_api() -> *const LogosAsyncProviderApi;
    fn dup2(from: i32, to: i32) -> i32;
}

pub const PAYER: &str = "efefefef";

pub fn registry() -> String {
    format!("logos:devnet:{}", "ab".repeat(32))
}

/// A registry whose reads lez_rln_module holds.
pub fn held_registry() -> String {
    format!("logos:devnet:{}", "cd".repeat(32))
}

pub fn scope() -> String {
    "01".repeat(32)
}

pub fn now() -> String {
    let since = std::time::UNIX_EPOCH.elapsed().unwrap();
    since.as_secs().to_string()
}

pub fn until(what: &str, secs: u64, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !done() {
        assert!(Instant::now() < end, "never: {what}\n{}", stderr());
        std::thread::sleep(Duration::from_millis(10));
    }
}

// -- lez_rln_module and the Runtime -------------------------------------------------------------

struct Lez {
    replies: HashMap<&'static str, String>,
    held: HashSet<String>,
    calls: Vec<String>,
    events: Vec<(String, String)>,
}

static LEZ: Mutex<Option<Lez>> = Mutex::new(None);

fn lez<T>(f: impl FnOnce(&mut Lez) -> T) -> T {
    f(LEZ.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| {
        let path = r#""path_elements":["P"],"path_indices":[1,1,0,0,0,0,0,0,0,0]"#
            .replace("P", &vec!["00".repeat(32); 10].join("\",\""));
        let replies = [
            ("use_network", r#"{"accepted":true,"detail":"","retry":false}"#.to_owned()),
            ("get_valid_roots", valid_roots(&["00".repeat(31) + "01"])),
            ("get_merkle_proofs", format!("[{{{path}}}]")),
            ("wallet_status", format!(r#"{{"detail":"","payer":"{PAYER}","state":"ready"}}"#)),
            ("check_registry", r#"{"status":"ok"}"#.to_owned()),
            (
                "get_registry_bounds",
                r#"{"max_rate_limit":100,"min_rate_limit":1,"price_per_unit":"1000"}"#.to_owned(),
            ),
            (
                "get_fee_state",
                r#"{"height":5,"next_base_fee_exec_ceiling":9,"next_base_fee_stor_ceiling":1}"#
                    .to_owned(),
            ),
            ("get_native_balance", balance("0")),
            ("register_member", r#"{"leaf_index":3,"pending":true,"tx_result":"{}"}"#.to_owned()),
            (
                "get_membership",
                r#"{"leaf_index":3,"rate_limit":5,"registered":true,"state":"active"}"#.to_owned(),
            ),
        ];
        Lez { replies: replies.into(), held: HashSet::new(), calls: Vec::new(), events: Vec::new() }
    }))
}

pub fn balance(n: &str) -> String {
    format!(r#"{{"account":"{PAYER}","balance":"{n}"}}"#)
}

pub fn valid_roots(roots: &[String]) -> String {
    format!(r#"{{"depth":10,"valid_roots":["{}"]}}"#, roots.join("\",\""))
}

/// What `method` answers from now on.
pub fn say(method: &'static str, reply: String) {
    lez(|l| l.replies.insert(method, reply));
}

/// `method` on `account` is not answered.
pub fn hold(method: &str, account: &str) {
    lez(|l| l.held.insert(format!("{method} {account}")));
}

/// How often `method` reached lez_rln_module; "" counts every call.
pub fn calls(method: &str) -> usize {
    lez(|l| l.calls.iter().filter(|c| c.starts_with(method)).count())
}

/// The events published so far: their names, and `previous>state`.
pub fn events() -> Vec<(String, String)> {
    lez(|l| l.events.clone())
}

fn text(s: &str) -> Vec<u8> {
    cbor::encode(&Value::Map(vec![(Value::text("value"), Value::text(s))])).unwrap()
}

fn id<const MAX: u64>(s: &str) -> BoundedText<1, MAX> {
    BoundedText::new(s).unwrap()
}

fn a_ready_route() -> Vec<u8> {
    let runtime = RuntimeInstanceId(id("runtime"));
    to_cbor(&EstablishRouteResponse {
        continuations: vec![],
        partial: false,
        routes: vec![RouteRecord {
            access: RouteAccess { methods: None, publish_events: None, subscribe_events: None },
            consumer: ConsumerReference::LogosNsRuntimeModuleInstanceAddress(
                ModuleInstanceAddress {
                    module_instance_id: ModuleInstanceId(id("rln-1")),
                    runtime_instance_id: runtime,
                },
            ),
            decision_id: None,
            expected_contract: None,
            expires_at: None,
            failure: None,
            instance: None,
            invocation: None,
            module: ModuleName(id("lez_rln_module")),
            route: RouteId(id("route-1")),
            state: RouteState::Ready,
            target_provider: ModuleProviderAddress {
                provider: ModuleProviderId(id("lez-1")),
                runtime_instance_id: None,
            },
        }],
    })
}

/// An outbound call: its answer, or `None` while it is held.
struct Call {
    callbacks: LogosAsyncCallbacks,
    answer: Option<Vec<u8>>,
    completed: AtomicBool,
}

impl Call {
    fn complete(&self, code: ErrorCode) {
        if self.completed.swap(true, Ordering::SeqCst) {
            return;
        }
        let bytes: &[u8] = match (&self.answer, code) {
            (Some(b), ErrorCode::Ok) => b,
            _ => &[],
        };
        let r = LogosResult { code: code.raw(), ..LogosResult::OK };
        // SAFETY: the callbacks the module gave, called once.
        unsafe {
            (self.callbacks.complete.unwrap())(
                self.callbacks.user_data,
                r,
                bytes.as_ptr(),
                bytes.len(),
                LogosResponseOwner::EMPTY,
            )
        }
    }
}

// SAFETY: the callbacks are called once, from any thread (INTERFACE §2.8).
unsafe impl Send for Call {}
unsafe impl Sync for Call {}

unsafe extern "C" fn call_submit(call: *mut LogosAsyncCall) {
    let at = (*call).state.cast::<Call>();
    if (*at).answer.is_some() {
        Arc::increment_strong_count(at);
        let call = Arc::from_raw(at);
        std::thread::spawn(move || call.complete(ErrorCode::Ok));
    }
}

unsafe extern "C" fn call_cancel(call: *mut LogosAsyncCall) {
    (*(*call).state.cast::<Call>()).complete(ErrorCode::Cancelled);
}

unsafe extern "C" fn call_release(call: *mut LogosAsyncCall) {
    Arc::from_raw((*call).state.cast::<Call>()).complete(ErrorCode::Cancelled);
}

static CALL_VTABLE: LogosAsyncCallVtable = LogosAsyncCallVtable {
    abi_version: LOGOS_ASYNC_CALL_ABI_VERSION,
    struct_size: size_of::<LogosAsyncCallVtable>(),
    submit: Some(call_submit),
    cancel: Some(call_cancel),
    release: Some(call_release),
};

unsafe fn prepared(
    answer: Option<Vec<u8>>,
    callbacks: *const LogosAsyncCallbacks,
    out: *mut LogosAsyncCall,
) -> LogosResult {
    let call = Call { callbacks: callbacks.read(), answer, completed: AtomicBool::new(false) };
    let state = Arc::into_raw(Arc::new(call)).cast_mut().cast();
    out.write(LogosAsyncCall { vtable: &CALL_VTABLE, state });
    LogosResult::OK
}

unsafe extern "C" fn rc_prepare(
    _: *const LogosRuntimeControlBinding,
    method: *const c_char,
    _: *const u8,
    _: usize,
    _: *const LogosAsyncOptions,
    callbacks: *const LogosAsyncCallbacks,
    out: *mut LogosAsyncCall,
) -> LogosResult {
    assert_eq!(CStr::from_ptr(method), c"establish_route");
    prepared(Some(a_ready_route()), callbacks, out)
}

/// The module's account arguments, in the requests that have one.
fn account_of(params: &[u8]) -> String {
    let v = cbor::decode(params, &DecodeOptions::PAYLOAD).unwrap();
    ["config_account_id", "rln_account_id_hex"]
        .iter()
        .find_map(|k| v.get(k).and_then(Value::as_str))
        .unwrap_or_default()
        .to_owned()
}

unsafe extern "C" fn route_prepare(
    _: *mut LogosRouteHandle,
    method: *const c_char,
    params: *const u8,
    len: usize,
    _: *const LogosAsyncOptions,
    callbacks: *const LogosAsyncCallbacks,
    out: *mut LogosAsyncCall,
) -> LogosResult {
    let method = CStr::from_ptr(method).to_str().unwrap();
    let params = if len == 0 { &[] } else { std::slice::from_raw_parts(params, len) };
    let call = format!("{method} {}", account_of(params));
    let answer = lez(|l| {
        let answer = (!l.held.contains(&call)).then(|| text(&l.replies[method]));
        l.calls.push(call);
        answer
    });
    prepared(answer, callbacks, out)
}

unsafe extern "C" fn rc_materialize(
    _: *const LogosRuntimeControlBinding,
    _: *const c_char,
    _: *const [u8; 32],
    _: *const u8,
    _: usize,
    out: *mut LogosRouteHandle,
) -> LogosResult {
    out.write(LogosRouteHandle { vtable: &ROUTE_VTABLE, state: std::ptr::dangling_mut() });
    LogosResult::OK
}

// What the module never uses, or what has nothing to do here.

unsafe extern "C" fn rc_call(
    _: *const LogosRuntimeControlBinding,
    _: *const c_char,
    _: *const u8,
    _: usize,
    _: *mut *mut u8,
    _: *mut usize,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_free(_: *const LogosRuntimeControlBinding, _: *mut u8, _: usize) {}
unsafe extern "C" fn rc_subscribe(
    _: *const LogosRuntimeControlBinding,
    _: *const c_char,
    _: Option<LogosEventHandler>,
    _: *mut c_void,
    _: *mut LogosSubscriptionId,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_unsubscribe(
    _: *const LogosRuntimeControlBinding,
    _: LogosSubscriptionId,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_connect(
    _: *const LogosRuntimeControlBinding,
    _: *const u8,
    _: usize,
    _: *const [u8; 32],
    _: *mut LogosRuntimeControlBinding,
    _: *mut u64,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn rc_release(_: *mut LogosRuntimeControlBinding) {}
unsafe extern "C" fn rc_observe(
    _: *const LogosRuntimeControlBinding,
    _: Option<LogosSubscriptionEndHandler>,
    _: *mut c_void,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn route_call(
    _: *mut LogosRouteHandle,
    _: *const c_char,
    _: *const u8,
    _: usize,
    _: *mut *mut u8,
    _: *mut usize,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn route_free(_: *mut LogosRouteHandle, _: *mut u8, _: usize) {}
unsafe extern "C" fn route_subscribe(
    _: *mut LogosRouteHandle,
    _: *const c_char,
    _: Option<LogosEventHandler>,
    _: *mut c_void,
    _: *mut LogosSubscriptionId,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn route_unsubscribe(
    _: *mut LogosRouteHandle,
    _: LogosSubscriptionId,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn route_release(_: *mut LogosRouteHandle) {}
unsafe extern "C" fn route_observe(
    _: *mut LogosRouteHandle,
    _: Option<LogosRouteEndHandler>,
    _: *mut c_void,
) -> LogosResult {
    LogosResult::OK
}
unsafe extern "C" fn route_observe_subscription(
    _: *mut LogosRouteHandle,
    _: Option<LogosSubscriptionEndHandler>,
    _: *mut c_void,
) -> LogosResult {
    LogosResult::OK
}

static RC_VTABLE: LogosRuntimeControlVtable = LogosRuntimeControlVtable {
    abi_version: LOGOS_RUNTIME_CONTROL_VTABLE_ABI_VERSION,
    struct_size: size_of::<LogosRuntimeControlVtable>(),
    schema_root: logos_sdk::runtime_control::PRIMARY_ROOT,
    call: Some(rc_call),
    release_response: Some(rc_free),
    subscribe: Some(rc_subscribe),
    unsubscribe: Some(rc_unsubscribe),
    materialize_route: Some(rc_materialize),
    connect_remote: Some(rc_connect),
    release: Some(rc_release),
    prepare_call: Some(rc_prepare),
    observe_subscription_end: Some(rc_observe),
};

static ROUTE_VTABLE: LogosRouteVtable = LogosRouteVtable {
    abi_version: LOGOS_ROUTE_VTABLE_ABI_VERSION,
    struct_size: size_of::<LogosRouteVtable>(),
    call: Some(route_call),
    release_response: Some(route_free),
    subscribe: Some(route_subscribe),
    unsubscribe: Some(route_unsubscribe),
    release: Some(route_release),
    prepare_call: Some(route_prepare),
    observe_end: Some(route_observe),
    observe_subscription_end: Some(route_observe_subscription),
};

unsafe extern "C" fn publish(
    _: *mut c_void,
    name: *const c_char,
    data: *const u8,
    len: usize,
) -> LogosErrorCode {
    let v = cbor::decode(std::slice::from_raw_parts(data, len), &DecodeOptions::PAYLOAD).unwrap();
    let of = |k| v.get(k).and_then(Value::as_str).unwrap_or("?").to_owned();
    let event = (
        CStr::from_ptr(name).to_str().unwrap().to_owned(),
        format!("{}>{}", of("previous"), of("state")),
    );
    lez(|l| l.events.push(event));
    LOGOS_OK
}

// -- the module ---------------------------------------------------------------------------------

unsafe extern "C" fn no_current(_: *mut c_void) -> *const LogosInvocationContext {
    std::ptr::null()
}

/// One call of the module: its Runtime side.
#[repr(C)]
struct Deferred {
    raw: LogosProviderInvocation, // first: the module gives its address back
    context: LogosInvocationContext,
    cancelled: AtomicBool,
    answer: Mutex<Option<(ErrorCode, Vec<u8>)>>,
    came: Condvar,
}

unsafe extern "C" fn is_cancelled(ctx: *const LogosInvocationContext) -> bool {
    (*(*ctx).state.cast::<Deferred>()).cancelled.load(Ordering::SeqCst)
}
unsafe extern "C" fn no_caller(
    _: *const LogosInvocationContext,
    _: *mut LogosCallerView,
) -> LogosResult {
    LogosResult { code: ErrorCode::NotReady.raw(), ..LogosResult::OK }
}
unsafe extern "C" fn no_publish(
    _: *const LogosInvocationContext,
    _: *const c_char,
    _: *const u8,
    _: usize,
) -> LogosResult {
    LogosResult { code: ErrorCode::NotReady.raw(), ..LogosResult::OK }
}

static CONTEXT_VTABLE: LogosInvocationContextVtable = LogosInvocationContextVtable {
    abi_version: LOGOS_INVOCATION_CONTEXT_ABI_VERSION,
    struct_size: size_of::<LogosInvocationContextVtable>(),
    caller: Some(no_caller),
    is_cancelled: Some(is_cancelled),
    publish: Some(no_publish),
};

unsafe extern "C" fn deferred_complete(
    inv: *mut LogosProviderInvocation,
    r: LogosResult,
    bytes: *const u8,
    len: usize,
    mut owner: LogosResponseOwner,
) {
    let d = &*inv.cast::<Deferred>();
    let bytes = if len == 0 { vec![] } else { std::slice::from_raw_parts(bytes, len).to_vec() };
    let code = ErrorCode::from_raw(r.code).unwrap();
    assert!(d.answer.lock().unwrap().replace((code, bytes)).is_none(), "completed twice");
    owner.clear();
    d.came.notify_all();
}

unsafe extern "C" fn deferred_release(_: *mut LogosProviderInvocation) {}

/// A call that is out.
#[derive(Clone, Copy)]
pub struct Out(&'static Deferred);

// SAFETY: the module's pointers are read through the ABI only, from any thread.
unsafe impl Send for Out {}
unsafe impl Sync for Out {}

impl Out {
    pub fn answered(self) -> bool {
        self.0.answer.lock().unwrap().is_some()
    }

    /// The call's code and response.
    pub fn wait(self) -> (ErrorCode, Value) {
        let mut g = self.0.answer.lock().unwrap();
        while g.is_none() {
            let (next, late) = self.0.came.wait_timeout(g, Duration::from_secs(60)).unwrap();
            g = next;
            assert!(!late.timed_out(), "a call hung\n{}", stderr());
        }
        let (code, bytes) = g.clone().unwrap();
        let v = match bytes.is_empty() {
            true => Value::Map(vec![]),
            false => cbor::decode(&bytes, &DecodeOptions::PAYLOAD).unwrap(),
        };
        (code, v)
    }

    /// The method's `value`, as JSON.
    pub fn value(self) -> serde_json::Value {
        let (code, v) = self.wait();
        let text = v.get("value").and_then(Value::as_str);
        serde_json::from_str(text.unwrap_or_else(|| panic!("{code:?} {v:?}"))).unwrap()
    }

    /// The `kind` of the method's failure.
    pub fn failure(self) -> String {
        let (code, v) = self.wait();
        let kind = v.get("failure").and_then(|f| f.get("kind")).and_then(Value::as_str);
        kind.unwrap_or_else(|| panic!("{code:?} {v:?}")).to_owned()
    }

    pub fn cancel(self, m: &Module) {
        self.0.cancelled.store(true, Ordering::SeqCst);
        let inv = std::ptr::from_ref(self.0).cast_mut().cast();
        // SAFETY: the instance is live and the invocation is leaked.
        unsafe { ((*logos_rln_module_MODULE_async_api()).request_cancel.unwrap())(m.0, inv) }
    }
}

pub struct Module(*mut LogosModuleContext, Mutex<BTreeMap<String, usize>>);

static DIR: OnceLock<PathBuf> = OnceLock::new();

/// What the process has written to standard error: the crate's and the module's lines.
pub fn stderr() -> String {
    std::fs::read_to_string(DIR.get().unwrap().with_extension("stderr")).unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn require_build_user() {
    #[repr(C)]
    struct Passwd {
        name: *const c_char, // the first member; the rest is not read
    }
    extern "C" {
        fn geteuid() -> u32;
        fn getpwuid(uid: u32) -> *const Passwd;
    }
    // SAFETY: one thread reads the entry, at once.
    let name = unsafe {
        let pw = getpwuid(geteuid());
        if pw.is_null() {
            String::new()
        } else {
            CStr::from_ptr((*pw).name).to_string_lossy().into()
        }
    };
    let n = name.strip_prefix("_nixbld").unwrap_or_default();
    if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        println!(
            "rln_module's whole-module suites run on macOS only inside a Nix build, as a \
             `_nixbld` user: the crate's keychain backend runs the real /usr/bin/security. This \
             one runs as {name}."
        );
        std::process::exit(2);
    }
}

#[cfg(not(target_os = "macos"))]
fn require_build_user() {}

impl Module {
    /// `_MODULE_init` on a fresh state directory.
    pub fn start(provision: bool, registries: Option<String>) -> Module {
        require_build_user();
        let dir = std::env::temp_dir().join(format!("rln-whole-module-{}", std::process::id()));
        DIR.set(dir.clone()).expect("one instance per process");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let err = std::fs::File::create(dir.with_extension("stderr")).unwrap();
        // SAFETY: two open descriptors.
        assert!(unsafe { dup2(err.as_raw_fd(), 2) } >= 0);

        let registries = registries.map(|r| {
            vec![ConfigRegistry {
                registry_id: BoundedText::new(r).unwrap(),
                epoch_size_sec: None,
                max_epoch_gap: None,
            }]
        });
        let value = to_cbor(&Configuration {
            epoch_size_sec: 600,
            max_epoch_gap: None,
            provision,
            rate_limit: Some(5),
            registries,
            log: Some(ConfigLog { level: Some(ConfigLogLevel::Arm0) }), // info: the destroy line
        });
        let roots = &rln_module_types::configuration::ROOTS;
        let configuration = to_cbor(&ConfigurationInput {
            schema_commitment: SchemaCommitment {
                schema_root: roots.schema_root,
                schema_subtree_root: roots.subtree_root,
            },
            value: ConfigurationValue(BoundedBytes::new(value).unwrap()),
            value_revision: 1,
        });
        let control = Box::leak(Box::new(LogosRuntimeControlBinding {
            vtable: &RC_VTABLE,
            state: std::ptr::dangling_mut(),
        }));
        let state_dir = CString::new(dir.to_str().unwrap()).unwrap();
        let input = LogosModuleInitInput {
            abi_version: LOGOS_MODULE_INIT_ABI_VERSION,
            struct_size: size_of::<LogosModuleInitInput>(),
            runtime_control: control,
            publish_user_data: std::ptr::null_mut(),
            publish: Some(publish),
            state_dir: state_dir.as_ptr(),
            configuration_cbor: configuration.as_ptr(),
            configuration_cbor_len: configuration.len(),
            invocation_access: LogosInvocationAccess {
                state: std::ptr::dangling_mut(),
                current: Some(no_current),
            },
        };
        let mut module = std::ptr::null_mut();
        // SAFETY: a valid initialization input.
        let r = unsafe { logos_rln_module_MODULE_init(&input, &mut module) };
        // SAFETY: a result's message is null or a C string that lives until the next call.
        let why = (!r.message.is_null()).then(|| unsafe { CStr::from_ptr(r.message) });
        assert_eq!(r.code, LOGOS_OK, "{why:?} {}", stderr());
        Module(module, Mutex::default())
    }

    /// Submits `method` with text arguments; `leaf_index` is a number.
    pub fn call(&self, method: &str, arguments: &[(&str, &str)]) -> Out {
        let mut map: Vec<_> = arguments
            .iter()
            .map(|(k, v)| match *k {
                "leaf_index" => (Value::text(k), Value::int(v.parse().unwrap())),
                _ => (Value::text(k), Value::text(v)),
            })
            .collect();
        map.sort_by_key(|(k, _)| cbor::encode(k).unwrap());
        *self.1.lock().unwrap().entry(method.to_owned()).or_default() += 1;
        let params: &[u8] = Vec::leak(cbor::encode(&Value::Map(map)).unwrap());
        let d: &'static mut Deferred = Box::leak(Box::new(Deferred {
            raw: LogosProviderInvocation {
                abi_version: LOGOS_ASYNC_PROVIDER_ABI_VERSION,
                struct_size: size_of::<LogosProviderInvocation>(),
                method: CString::new(method).unwrap().into_raw(),
                params_cbor: params.as_ptr(),
                params_cbor_len: params.len(),
                context: std::ptr::null(),
                complete: Some(deferred_complete),
                execution_release: Some(deferred_release),
            },
            context: LogosInvocationContext {
                vtable: &CONTEXT_VTABLE,
                state: std::ptr::null_mut(),
            },
            cancelled: AtomicBool::new(false),
            answer: Mutex::new(None),
            came: Condvar::new(),
        }));
        let at: *mut Deferred = d;
        // SAFETY: the invocation is leaked, and the instance is live.
        unsafe {
            (*at).context.state = at.cast();
            (*at).raw.context = &raw const (*at).context;
            ((*logos_rln_module_MODULE_async_api()).submit.unwrap())(self.0, at.cast());
            Out(&*at)
        }
    }

    /// How often each method was called.
    pub fn made(&self) -> BTreeMap<String, usize> {
        self.1.lock().unwrap().clone()
    }

    /// `get_membership_state`'s provisioning step and detail.
    pub fn provisioning(&self) -> String {
        let v = self.scoped("get_membership_state", &[]).value();
        format!("{} {}", v["provisioning"]["step"], v["provisioning"]["detail"])
    }

    /// Waits until the provisioning pass waits for the payer's first balance to rise.
    pub fn until_unfunded(&self) {
        until("the pass waits for funds", 20, || {
            let p = self.provisioning();
            p.contains("awaiting_funding") && p.contains("it holds 0")
        });
    }

    /// A call on the registry and application of this suite.
    pub fn scoped(&self, method: &str, more: &[(&str, &str)]) -> Out {
        let (registry, scope) = (registry(), scope());
        let mut all = vec![("registry_id", registry.as_str()), ("rln_identifier_hex", &scope)];
        all.extend_from_slice(more);
        self.call(method, &all)
    }

    /// `_MODULE_destroy`: how long it took, how many lane workers it left in a handler, and the
    /// module's census.
    pub fn destroy(&self) -> (Duration, usize, serde_json::Value) {
        let (tx, rx) = mpsc::channel();
        let at = self.0 as usize;
        std::thread::spawn(move || {
            let began = Instant::now();
            // SAFETY: the instance is live, and is destroyed once.
            unsafe { logos_rln_module_MODULE_destroy(at as *mut LogosModuleContext) };
            tx.send(began.elapsed()).unwrap();
        });
        let took = rx.recv_timeout(Duration::from_secs(60)).expect("destroy hung");
        let all = stderr();
        let line = all.lines().find(|l| l.contains("lane workers still in a handler: "));
        let line = line.unwrap_or_else(|| panic!("no destroy line\n{all}"));
        let (left, census) =
            line.split_once("in a handler: ").unwrap().1.split_once("; census ").unwrap();
        (took, left.parse().unwrap(), serde_json::from_str(census).unwrap())
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        if let Some(dir) = DIR.get() {
            if !std::thread::panicking() {
                let _ = std::fs::remove_dir_all(dir);
                let _ = std::fs::remove_file(dir.with_extension("stderr"));
            }
        }
    }
}

/// This process's threads by name (Linux and Android).
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn threads_named(name: &str) -> usize {
    let tasks = std::fs::read_dir("/proc/self/task").unwrap();
    tasks
        .filter_map(|t| std::fs::read_to_string(t.ok()?.path().join("comm")).ok())
        .filter(|comm| comm.trim() == name)
        .count()
}

/// What this process holds in memory: (resident now, the highest resident so far), in bytes.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn resident() -> (u64, u64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let kib = |key: &str| -> u64 {
        let line = status.lines().find(|l| l.starts_with(key)).unwrap();
        line[key.len()..].trim().trim_end_matches("kB").trim().parse::<u64>().unwrap() * 1024
    };
    (kib("VmRSS:"), kib("VmHWM:"))
}

/// What this process holds in memory: (resident now, the highest resident so far), in bytes.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn resident() -> (u64, u64) {
    #[repr(C)]
    #[derive(Default)]
    struct MachTaskBasicInfo {
        virtual_size: u64,
        resident_size: u64,
        resident_size_max: u64,
        user_time: [i32; 2],
        system_time: [i32; 2],
        policy: i32,
        suspend_count: i32,
    }
    extern "C" {
        static mach_task_self_: u32;
        fn task_info(task: u32, flavor: i32, info: *mut MachTaskBasicInfo, count: *mut u32) -> i32;
    }
    const MACH_TASK_BASIC_INFO: i32 = 20;
    let mut info = MachTaskBasicInfo::default();
    let mut count = (std::mem::size_of::<MachTaskBasicInfo>() / 4) as u32;
    // SAFETY: the task's own port, and a buffer of the size the count gives.
    let kr = unsafe { task_info(mach_task_self_, MACH_TASK_BASIC_INFO, &mut info, &mut count) };
    assert_eq!(kr, 0, "task_info");
    (info.resident_size, info.resident_size_max)
}

/// Runs `f`, and prints how long it took and the memory it took (mobile plan M2.3: the time and the
/// peak memory of one proof). The resident size is sampled every millisecond while `f` runs.
pub fn measured<R>(what: &str, f: impl FnOnce() -> R) -> R {
    let mib = |b: u64| b as f64 / (1024.0 * 1024.0);
    let (before, _) = resident();
    let done = Arc::new(AtomicBool::new(false));
    let sampler = {
        let done = Arc::clone(&done);
        std::thread::spawn(move || {
            let mut peak = 0;
            while !done.load(Ordering::SeqCst) {
                peak = peak.max(resident().0);
                std::thread::sleep(Duration::from_millis(1));
            }
            peak
        })
    };
    let start = Instant::now();
    let r = f();
    let took = start.elapsed();
    done.store(true, Ordering::SeqCst);
    let peak = sampler.join().unwrap().max(resident().0);
    let (_, process_peak) = resident();
    // Write directly to stdout so libtest's output capture does not hide the line when test runners
    // invoke the binary without `--nocapture`.
    use std::io::Write as _;
    let _ = writeln!(
        std::io::stdout(),
        "M2.3 {what}: {:.1} ms; resident {:.1} MiB before, {:.1} MiB at most while it ran \
         (+{:.1} MiB); the process's highest so far {:.1} MiB",
        took.as_secs_f64() * 1000.0,
        mib(before),
        mib(peak),
        mib(peak.saturating_sub(before)),
        mib(process_peak),
    );
    r
}
