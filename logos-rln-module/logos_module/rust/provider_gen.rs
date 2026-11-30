// rln_module's Rust SDK adapter (stepSDK-plan §5, §6.5, §7.1 R7; DECISIONS G605).
//
// Copied by Nix to `rust-lib/generated/provider_gen.rs`, the path the unchanged upstream crate's
// `src/lib.rs` includes inside `mod generated`. Exports `logos_rln_module_MODULE_*` and
// `logos_rln_module_CALL_*` (including `_MODULE_async_api`) directly via `logos-sdk-rust`
// with zero Nim runtime and zero Nim kit, and bridges outbound calls to `lez_rln_module` over
// `logos_sdk::consumer::RouteSet` + the generated `lez_rln_module_client::Client`.

#[path = "rln_module_types.rs"]
mod rln_module_types;
#[path = "rln_module_provider.rs"]
mod rln_module_provider;
#[path = "rln_module_module.rs"]
mod rln_module_module;
#[path = "lez_rln_module_types.rs"]
mod lez_rln_module_types;
#[path = "lez_rln_module_client.rs"]
mod lez_rln_module_client;

/// Bridges exported C ABI symbols (including `_MODULE_async_api`) to `logos-sdk`'s confined runtime.
type Hooks = ::logos_rust_sdk::logos_sdk::async_provider::ConfinedHooks<
    rln_module_provider::ConfinedRuntime<RlnAdapter>,
>;

use ::logos_rust_sdk::logos_sdk as sdk;
use lez_rln_module_types::lez_rln as lez_t;
use rln_module_provider::ConfinedProvider;
use rln_module_types::configuration::rln::{ConfigLogLevel, Configuration};
use rln_module_types::rln as t;
use sdk::async_provider::{ConfinedModuleInit, ConfinedServices, Invocation};
use sdk::common::logos::SchemaCommitment;
use sdk::consumer::{PreparedCall, Route, RouteSet};
use sdk::executor::spawn_local;
use sdk::failure::{ErrorCode, Failure};
use sdk::lanes::{DestroyPolicy, FullQueuePolicy, LaneConfig, LanePool, LaneSubmitError};
use sdk::runtime_control::logos::runtime_control::{
    EstablishRouteRequest, EstablishRouteResponse, ProviderRequirementCardinality, RouteAccess,
    RouteState,
};
use sdk::typed::BoundedText;
use sdk::wipe::Sensitive;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ffi::c_int;
use std::future::Future;
use std::io::Write;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex, Once};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

/// This module's own name, from the LIDL contract.
pub const LOGOS_MODULE_NAME: &str = "liblogos_rln_module";
const LOGOS_MODULE_VERSION: &str = "0.12.0";

const FAST_WORKERS: usize = 2;
const GENERAL_WORKERS: usize = 4;
const READY_TIMEOUT_MS: u64 = 10_000;
const SHUTDOWN_WAIT_MS: u64 = 200;
const MAX_MESSAGE: usize = 1024;
const LEZ_MODULE_NAME: &str = "liblogos_lez_rln_module";

/// `lez_rln_module`'s contract root (matching `lez_rln_module_module.rs` `CALL_SURFACE`).
const LEZ_CONTRACT_ROOT: [u8; 32] = [
    0x06, 0xb2, 0x80, 0x59, 0x38, 0x3f, 0xcd, 0xde, 0x7c, 0x29, 0x84, 0xb9, 0x45, 0xeb, 0x73, 0xf7,
    0x63, 0x9e, 0x7e, 0x2e, 0xfe, 0x6f, 0x7f, 0x70, 0x55, 0xf6, 0xce, 0x0f, 0xe9, 0x73, 0xb8, 0x6c,
];

const LEZ_CONTRACT_CDDL: &str =
    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated/lez_rln_module.cddl"));

// -- logging ----------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum LogLevel {
    Trace = 0,
    Debug = 1,
    Info = 2,
    Notice = 3,
    Warn = 4,
    Error = 5,
    Fatal = 6,
    None = 7,
}

impl LogLevel {
    fn as_str(self) -> &'static str {
        match self {
            LogLevel::Trace => "trace",
            LogLevel::Debug => "debug",
            LogLevel::Info => "info",
            LogLevel::Notice => "notice",
            LogLevel::Warn => "warn",
            LogLevel::Error => "error",
            LogLevel::Fatal => "fatal",
            LogLevel::None => "none",
        }
    }
}

static LOG_LEVEL: Mutex<LogLevel> = Mutex::new(LogLevel::Warn);

fn set_log_level(level: LogLevel) {
    *LOG_LEVEL.lock().unwrap_or_else(|e| e.into_inner()) = level;
}

fn log_msg(level: LogLevel, msg: &str) {
    let cur = *LOG_LEVEL.lock().unwrap_or_else(|e| e.into_inner());
    if level < cur || cur == LogLevel::None {
        return;
    }
    let line = format!("rln_module {}: {}\n", level.as_str(), msg);
    let _ = std::io::stderr().write_all(line.as_bytes());
}

// -- context ----------------------------------------------------------------------------------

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

// -- call census (N-5d.7b; DECISIONS G656) ----------------------------------------------------

static CENSUS: Mutex<BTreeMap<String, BTreeMap<String, u64>>> = Mutex::new(BTreeMap::new());

fn tally(point: &str, key: &str) {
    let mut c = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
    *c.entry(point.to_owned()).or_default().entry(key.to_owned()).or_insert(0) += 1;
}

fn census_json() -> String {
    let c = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
    serde_json::to_string(&*c).unwrap_or_else(|_| "{}".into())
}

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

// -- LIDL trait (kept verbatim for the unchanged upstream crate) ------------------------------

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

// -- crate instance & install hook ------------------------------------------------------------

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
        pub(super) fn logos_module_install();
    }
}

fn ensure_installed() -> Option<Registered> {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| unsafe { __logos_install_hook::logos_module_install() });
    *REGISTERED.lock().unwrap_or_else(|e| e.into_inner())
}

// -- events -----------------------------------------------------------------------------------

static CLOSED: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);
static EVENT_SERVICES: Mutex<Option<ConfinedServices>> = Mutex::new(None);

/// Typed emitter for `membership_state_changed`. Called from any crate thread; publishes via
/// `logos-sdk`'s confined publisher thread (G337). An event after `_destroy` is dropped.
pub fn emit_membership_state_changed(
    registry_id: &str,
    rln_identifier: &str,
    membership_hash: &str,
    state: &str,
    previous: &str,
) {
    if CLOSED.load(Ordering::SeqCst) {
        tally("event_dropped", "membership_state_changed");
        return;
    }
    let services = EVENT_SERVICES.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let Some(services) = services else {
        tally("event_dropped", "membership_state_changed");
        return;
    };
    tally("event_posted", "membership_state_changed");
    let ev = (|| -> Option<t::MembershipStateChangedEvent> {
        Some(t::MembershipStateChangedEvent {
            registry_id: BoundedText::<0, 256>::new(registry_id.to_owned()).ok()?,
            rln_identifier: BoundedText::<0, 130>::new(rln_identifier.to_owned()).ok()?,
            membership_hash: BoundedText::<0, 130>::new(membership_hash.to_owned()).ok()?,
            state: BoundedText::<1, 64>::new(state.to_owned()).ok()?,
            previous: BoundedText::<0, 64>::new(previous.to_owned()).ok()?,
        })
    })();
    let Some(ev) = ev else {
        tally("event_unpublished", "membership_state_changed/unreadable");
        log_msg(LogLevel::Warn, "an unreadable membership_state_changed from the crate");
        return;
    };
    match services.publish(&ev) {
        Ok(()) => tally("event_published", "membership_state_changed"),
        Err(f) => {
            tally("event_unpublished", "membership_state_changed/not_published");
            log_msg(
                LogLevel::Warn,
                &format!("membership_state_changed was not published: {:?}", f.code()),
            );
        }
    }
}

// -- configuration & settings -----------------------------------------------------------------

struct Settings {
    start_config: String,
    log_level: LogLevel,
}

fn map_log_level(l: &ConfigLogLevel) -> LogLevel {
    match l {
        ConfigLogLevel::Arm0 => LogLevel::Info,
        ConfigLogLevel::Arm1 => LogLevel::None,
        ConfigLogLevel::Arm2 => LogLevel::Warn,
        ConfigLogLevel::Arm3 => LogLevel::Debug,
        ConfigLogLevel::Arm4 => LogLevel::Error,
        ConfigLogLevel::Arm5 => LogLevel::Fatal,
        ConfigLogLevel::Arm6 => LogLevel::Trace,
        ConfigLogLevel::Arm7 => LogLevel::Notice,
    }
}

fn settings_of(config: &Configuration) -> Result<Settings, String> {
    if config.epoch_size_sec == 0 {
        return Err("epoch_size_sec is 0".into());
    }
    let mut c = serde_json::Map::new();
    c.insert("epoch_size_sec".into(), serde_json::Value::from(config.epoch_size_sec));
    c.insert("provision".into(), serde_json::Value::from(config.provision));
    if let Some(gap) = config.max_epoch_gap {
        if gap == 0 {
            return Err("max_epoch_gap is 0".into());
        }
        c.insert("max_epoch_gap".into(), serde_json::Value::from(gap));
    }
    if let Some(rate) = config.rate_limit {
        if rate == 0 {
            return Err("rate_limit is 0".into());
        }
        c.insert("rate_limit".into(), serde_json::Value::from(rate));
    }
    let mut regs = Vec::new();
    if let Some(list) = &config.registries {
        for r in list {
            let rid = r.registry_id.as_str();
            if rid.trim().is_empty() {
                return Err("a registry_id is empty".into());
            }
            let mut e = serde_json::Map::new();
            e.insert("registry_id".into(), serde_json::Value::from(rid));
            if let Some(es) = r.epoch_size_sec {
                if es == 0 {
                    return Err(format!("the epoch_size_sec of {rid} is 0"));
                }
                e.insert("epoch_size_sec".into(), serde_json::Value::from(es));
            }
            if let Some(mg) = r.max_epoch_gap {
                if mg == 0 {
                    return Err(format!("the max_epoch_gap of {rid} is 0"));
                }
                e.insert("max_epoch_gap".into(), serde_json::Value::from(mg));
            }
            regs.push(serde_json::Value::Object(e));
        }
    }
    c.insert("registries".into(), serde_json::Value::Array(regs));
    let log_level = config
        .log
        .as_ref()
        .and_then(|l| l.level.as_ref())
        .map(map_log_level)
        .unwrap_or(LogLevel::Warn);
    Ok(Settings {
        start_config: serde_json::Value::Object(c).to_string(),
        log_level,
    })
}

fn registry_canonical(raw: &str) -> String {
    let s = raw.trim();
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 || parts[0] != "logos" {
        return s.to_owned();
    }
    let mut account = parts[2].trim();
    if let Some(stripped) = account.strip_prefix("0x").or_else(|| account.strip_prefix("0X")) {
        account = stripped;
    }
    format!("logos:{}:{}", parts[1].to_ascii_lowercase(), account.to_ascii_lowercase())
}

fn crate_environment_set() -> Option<&'static str> {
    const CRATE_ENV: [&str; 1] = ["LOGOS_RLN_DISABLE_AUTO_UNLOCK"];
    for name in CRATE_ENV {
        if std::env::var_os(name).is_some() {
            return Some(name);
        }
    }
    None
}

fn check_started(text: &str, config: &Configuration) -> Result<(), String> {
    let doc: serde_json::Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(_) => {
            return Err(format!(
                "the crate's start answered {}",
                if text.is_empty() { "nothing" } else { text }
            ))
        }
    };
    let Some(obj) = doc.as_object() else {
        return Err(format!("the crate's start answered {text}"));
    };
    let Some(success) = obj.get("success").and_then(|v| v.as_bool()) else {
        return Err(format!("the crate's start answered {text}"));
    };
    if !success {
        let e = obj.get("error").map(|v| v.to_string()).unwrap_or_default();
        return Err(format!("the crate refused to start: {e}"));
    }
    let mut have: Vec<String> = Vec::new();
    if let Some(arr) = obj
        .get("value")
        .and_then(|v| v.get("registries"))
        .and_then(|v| v.as_array())
    {
        for x in arr {
            if let Some(s) = x.as_str() {
                have.push(s.to_owned());
            }
        }
    }
    let mut missing: Vec<String> = Vec::new();
    if let Some(regs) = &config.registries {
        for r in regs {
            let raw = r.registry_id.as_str();
            let canon = registry_canonical(raw);
            if !have.iter().any(|h| h == &canon) {
                missing.push(raw.to_owned());
            }
        }
    }
    if !missing.is_empty() {
        return Err(format!("the crate cannot read these registry ids: {}", missing.join(", ")));
    }
    Ok(())
}

// -- reply parsing & typed errors (plan §3.4; G540, G541) -------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dialect {
    Tstr,
    Result,
}

fn method_spec(meth: &str) -> Option<(Dialect, usize)> {
    match meth {
        "unlock_keystore" => Some((Dialect::Tstr, 4096)),
        "lock_keystore" => Some((Dialect::Tstr, 4096)),
        "unlock_keystore_auto" => Some((Dialect::Tstr, 4096)),
        "remember_keystore_password" => Some((Dialect::Tstr, 4096)),
        "register_membership" => Some((Dialect::Tstr, 16384)),
        "get_membership_state" => Some((Dialect::Tstr, 4096)),
        "get_memberships" => Some((Dialect::Tstr, 1048576)),
        "select_membership" => Some((Dialect::Tstr, 16384)),
        "get_merkle_proof" => Some((Dialect::Tstr, 262144)),
        "get_valid_roots" => Some((Dialect::Tstr, 65536)),
        "generate_proof" => Some((Dialect::Result, 16384)),
        "validate_proof" => Some((Dialect::Result, 16384)),
        "get_epoch_quota" => Some((Dialect::Result, 4096)),
        "get_registry_parameters" => Some((Dialect::Result, 4096)),
        _ => None,
    }
}

fn clip(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_owned();
    }
    let mut n = limit.saturating_sub(3);
    while n > 0 && !text.is_char_boundary(n) {
        n -= 1;
    }
    format!("{}...", &text[..n])
}

struct Refusal {
    class: t::FailureClass,
    kind: t::FailureKind,
    message: Option<String>,
}

fn refusal(class: t::FailureClass, kind: t::FailureKind, msg: Option<String>) -> Refusal {
    let message = msg.and_then(|s| if s.is_empty() { None } else { Some(clip(&s, MAX_MESSAGE)) });
    Refusal { class, kind, message }
}

fn malformed(msg: &str) -> Refusal {
    refusal(t::FailureClass::Permanent, t::FailureKind::MalformedReply, Some(msg.to_owned()))
}

fn to_rln_failure(r: Refusal) -> t::Failure {
    let message = r.message.and_then(|m| BoundedText::<1, 1024>::new(m).ok());
    t::Failure { class: r.class, kind: r.kind, message }
}

fn typed_error(e: &serde_json::Value) -> Option<Refusal> {
    let obj = e.as_object()?;
    let class = match obj.get("class")?.as_str()? {
        "not_ready" => t::FailureClass::NotReady,
        "transient" => t::FailureClass::Transient,
        "budget_exhausted" => t::FailureClass::BudgetExhausted,
        "permanent" => t::FailureClass::Permanent,
        _ => return None,
    };
    let kind = match obj.get("kind")?.as_str()? {
        "unknown_registry" => t::FailureKind::UnknownRegistry,
        "unknown_membership" => t::FailureKind::UnknownMembership,
        "provider_failure" => t::FailureKind::ProviderFailure,
        "locked" => t::FailureKind::Locked,
        "bad_password" => t::FailureKind::BadPassword,
        "no_usable_membership" => t::FailureKind::NoUsableMembership,
        "ambiguous_selection" => t::FailureKind::AmbiguousSelection,
        "invalid_argument" => t::FailureKind::InvalidArgument,
        "keychain_unavailable" => t::FailureKind::KeychainUnavailable,
        "internal" => t::FailureKind::Internal,
        "not_ready" => t::FailureKind::NotReady,
        "transient" => t::FailureKind::Transient,
        "budget_exhausted" => t::FailureKind::BudgetExhausted,
        "permanent" => t::FailureKind::Permanent,
        _ => return None,
    };
    let message = obj.get("message").and_then(|m| m.as_str()).map(|s| s.to_owned());
    Some(refusal(class, kind, message))
}

fn tstr_answer(text: String, bound: usize) -> Result<String, Refusal> {
    let doc: serde_json::Value = match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(v) if v.is_object() => v,
        _ => return Err(malformed("the crate's reply is not one JSON object")),
    };
    if let Some(e) = doc.get("error") {
        let Some(r) = typed_error(e) else {
            return Err(malformed("the crate's in-band error is not its typed object"));
        };
        return Err(r);
    }
    if text.len() > bound {
        return Err(refusal(
            t::FailureClass::Permanent,
            t::FailureKind::TooLarge,
            Some(format!("{} bytes", text.len())),
        ));
    }
    Ok(text)
}

fn result_answer(text: String, bound: usize) -> Result<String, Refusal> {
    let doc: serde_json::Value = match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(v) if v.is_object() => v,
        _ => return Err(malformed("the crate's envelope is not one JSON object")),
    };
    let obj = doc.as_object().expect("checked");
    if obj.len() != 3
        || !obj.contains_key("success")
        || !obj.contains_key("value")
        || !obj.contains_key("error")
    {
        return Err(malformed("the crate's envelope does not have its three keys"));
    }
    let Some(success) = obj.get("success").and_then(|v| v.as_bool()) else {
        return Err(malformed("the envelope's success is not a boolean"));
    };
    if success {
        if !obj.get("error").map(|v| v.is_null()).unwrap_or(false) {
            return Err(malformed("a successful envelope carries an error"));
        }
        if !obj.get("value").map(|v| v.is_object()).unwrap_or(false) {
            return Err(malformed("the envelope's value is not a JSON object"));
        }
        if text.len() > bound {
            return Err(refusal(
                t::FailureClass::Permanent,
                t::FailureKind::TooLarge,
                Some(format!("{} bytes", text.len())),
            ));
        }
        return Ok(text);
    }
    let Some(err_str) = obj.get("error").and_then(|v| v.as_str()) else {
        return Err(malformed("a failed envelope's error is not text"));
    };
    let Ok(inner) = serde_json::from_str::<serde_json::Value>(err_str) else {
        return Err(malformed("a failed envelope's error is not JSON"));
    };
    let Some(r) = typed_error(&inner) else {
        return Err(malformed("a failed envelope's error is not the crate's typed object"));
    };
    Err(r)
}

fn answer_of(meth: &str, raw: Option<serde_json::Value>) -> Result<String, Refusal> {
    let Some((dialect, bound)) = method_spec(meth) else {
        return Err(refusal(
            t::FailureClass::Permanent,
            t::FailureKind::Internal,
            Some(format!("not a method of the contract: {meth}")),
        ));
    };
    let Some(outer) = raw else {
        return Err(refusal(
            t::FailureClass::Permanent,
            t::FailureKind::Internal,
            Some(format!("the crate has no method {meth}")),
        ));
    };
    match dialect {
        Dialect::Tstr => match outer {
            serde_json::Value::String(s) => tstr_answer(s, bound),
            serde_json::Value::Object(map) => {
                let msg = map
                    .get("message")
                    .and_then(|m| m.as_str())
                    .unwrap_or("the call was refused")
                    .to_owned();
                Err(refusal(t::FailureClass::Permanent, t::FailureKind::InvalidArgument, Some(msg)))
            }
            _ => Err(malformed("an unreadable reply")),
        },
        Dialect::Result => {
            if let Some(map) = outer.as_object() {
                if map.contains_key("code") && map.contains_key("origin") {
                    let msg = map
                        .get("message")
                        .and_then(|m| m.as_str())
                        .unwrap_or("the call was refused")
                        .to_owned();
                    return Err(refusal(
                        t::FailureClass::Permanent,
                        t::FailureKind::InvalidArgument,
                        Some(msg),
                    ));
                }
            }
            result_answer(outer.to_string(), bound)
        }
    }
}

// -- rln -> lez_rln_module consumer route (logos_sdk::consumer::RouteSet + Client) ------------

fn lez_schema_cbor() -> Vec<u8> {
    // Deterministic CBOR map matching `logos-sdk-common` `schemaResponse`:
    // keys ordered by length then lex: "schema" (6), "interface_schemas" (17), "supporting_schemas" (18).
    let mut out = Vec::with_capacity(LEZ_CONTRACT_CDDL.len() + 64);
    sdk::cbor::write_map_head(&mut out, 3);
    sdk::cbor::write_text(&mut out, "schema");
    sdk::cbor::write_text(&mut out, LEZ_CONTRACT_CDDL);
    sdk::cbor::write_text(&mut out, "interface_schemas");
    sdk::cbor::write_array_head(&mut out, 0);
    sdk::cbor::write_text(&mut out, "supporting_schemas");
    sdk::cbor::write_array_head(&mut out, 0);
    out
}

fn no_client_text(why: &str, target: &str) -> String {
    format!("Failed to create protocol client for {target}: {why}")
}

enum LezCall {
    GetValidRoots(lez_t::GetValidRootsRequest),
    GetMerkleProofs(lez_t::GetMerkleProofsRequest),
    RegisterMember(lez_t::RegisterMemberRequest),
    GetNativeBalance(lez_t::GetNativeBalanceRequest),
    GetMembership(lez_t::GetMembershipRequest),
    GetRegistryBounds(lez_t::GetRegistryBoundsRequest),
    WalletStatus(lez_t::WalletStatusRequest),
    UseNetwork(lez_t::UseNetworkRequest),
    GetFeeState(lez_t::GetFeeStateRequest),
    CheckRegistry(lez_t::CheckRegistryRequest),
}

fn decode_lez_call(meth: &str, args_json: &str) -> Result<LezCall, String> {
    let args: Vec<serde_json::Value> = match serde_json::from_str::<serde_json::Value>(args_json) {
        Ok(serde_json::Value::Array(a)) => a,
        Ok(_) => return Err("the arguments are not a JSON array".into()),
        Err(_) => return Err("the arguments are not JSON".into()),
    };
    let str_arg = |i: usize| -> Result<String, String> {
        args.get(i)
            .and_then(|v| v.as_str())
            .map(|s| s.to_owned())
            .ok_or_else(|| format!("argument {i} is not a string"))
    };
    let acct_arg = |i: usize| -> Result<lez_t::AccountRef, String> {
        let s = str_arg(i)?;
        BoundedText::<0, 128>::new(s)
            .map(lez_t::AccountRef)
            .map_err(|_| format!("argument {i} exceeds account_ref bound"))
    };
    let check_arity = |n: usize| -> Result<(), String> {
        if args.len() != n {
            Err(format!("{meth} takes {n} arguments, not {}", args.len()))
        } else {
            Ok(())
        }
    };
    match meth {
        "get_valid_roots" => {
            check_arity(1)?;
            Ok(LezCall::GetValidRoots(lez_t::GetValidRootsRequest {
                rln_account_id_hex: acct_arg(0)?,
            }))
        }
        "get_merkle_proofs" => {
            check_arity(2)?;
            let leaf_indices_json = BoundedText::<2, 65536>::new(str_arg(1)?)
                .map_err(|_| "argument 1 out of bounds".to_owned())?;
            Ok(LezCall::GetMerkleProofs(lez_t::GetMerkleProofsRequest {
                config_account_id: acct_arg(0)?,
                leaf_indices_json,
            }))
        }
        "register_member" => {
            check_arity(4)?;
            let id_commitment_hex = BoundedText::<0, 128>::new(str_arg(2)?)
                .map_err(|_| "argument 2 out of bounds".to_owned())?;
            let rate_limit = args
                .get(3)
                .and_then(|v| v.as_i64())
                .ok_or_else(|| "argument 3 is not an integer".to_owned())?;
            Ok(LezCall::RegisterMember(lez_t::RegisterMemberRequest {
                config_account_id: acct_arg(0)?,
                payer_account_id: acct_arg(1)?,
                id_commitment_hex,
                rate_limit,
            }))
        }
        "get_native_balance" => {
            check_arity(1)?;
            Ok(LezCall::GetNativeBalance(lez_t::GetNativeBalanceRequest {
                account_id: acct_arg(0)?,
            }))
        }
        "get_membership" => {
            check_arity(2)?;
            let id_commitment_hex = BoundedText::<0, 128>::new(str_arg(1)?)
                .map_err(|_| "argument 1 out of bounds".to_owned())?;
            Ok(LezCall::GetMembership(lez_t::GetMembershipRequest {
                config_account_id: acct_arg(0)?,
                id_commitment_hex,
            }))
        }
        "get_registry_bounds" => {
            check_arity(1)?;
            Ok(LezCall::GetRegistryBounds(lez_t::GetRegistryBoundsRequest {
                config_account_id: acct_arg(0)?,
            }))
        }
        "wallet_status" => {
            check_arity(0)?;
            Ok(LezCall::WalletStatus(lez_t::WalletStatusRequest {}))
        }
        "use_network" => {
            check_arity(1)?;
            let reference = BoundedText::<0, 128>::new(str_arg(0)?)
                .map_err(|_| "argument 0 out of bounds".to_owned())?;
            Ok(LezCall::UseNetwork(lez_t::UseNetworkRequest { reference }))
        }
        "get_fee_state" => {
            check_arity(0)?;
            Ok(LezCall::GetFeeState(lez_t::GetFeeStateRequest {}))
        }
        "check_registry" => {
            check_arity(1)?;
            Ok(LezCall::CheckRegistry(lez_t::CheckRegistryRequest {
                config_account_id: acct_arg(0)?,
            }))
        }
        _ => Err(format!("lez_rln_module has no method {meth}")),
    }
}

fn lez_sibling_text(f: &lez_t::Failure) -> String {
    let name = match f.code {
        lez_t::FailureCode::InvalidCommitment => "invalid_commitment",
        lez_t::FailureCode::InvalidRateLimit => "invalid_rate_limit",
        lez_t::FailureCode::RegistryFull => "registry_full",
        lez_t::FailureCode::TreeFull => "tree_full",
        lez_t::FailureCode::InsufficientBalance => "insufficient_balance",
        lez_t::FailureCode::Failed
        | lez_t::FailureCode::TooLarge
        | lez_t::FailureCode::Stopping => "",
    };
    if name.is_empty() {
        return String::new();
    }
    let reason = f.detail.as_ref().map(|d| d.as_str()).unwrap_or("");
    let combined = if reason.is_empty() { name.to_owned() } else { format!("{name}: {reason}") };
    serde_json::json!({"error": combined}).to_string()
}

fn shim_reply_value(val: &str) -> Result<serde_json::Value, logos_rust_sdk::LogosError> {
    Ok(serde_json::Value::String(val.to_owned()))
}

fn shim_reply_failure(f: &lez_t::Failure) -> Result<serde_json::Value, logos_rust_sdk::LogosError> {
    Ok(serde_json::Value::String(lez_sibling_text(f)))
}

fn shim_reply_err(f: &Failure) -> Result<serde_json::Value, logos_rust_sdk::LogosError> {
    Err(logos_rust_sdk::LogosError::Other(format!(
        "{:?}: {}",
        f.code(),
        f.message().unwrap_or("")
    )))
}

static NEXT_RC_KEY: AtomicU64 = AtomicU64::new(1);

struct OneshotState<T> {
    value: Option<T>,
    waker: Option<Waker>,
}

struct OneshotSlot<T> {
    state: Mutex<OneshotState<T>>,
}

impl<T> OneshotSlot<T> {
    fn new() -> Arc<Self> {
        Arc::new(OneshotSlot { state: Mutex::new(OneshotState { value: None, waker: None }) })
    }

    fn send(&self, val: T) {
        let waker = {
            let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if g.value.is_some() {
                return;
            }
            g.value = Some(val);
            g.waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

struct RcEstablishFuture {
    _call: PreparedCall,
    slot: Arc<OneshotSlot<Result<EstablishRouteResponse, Failure>>>,
}

impl Future for RcEstablishFuture {
    type Output = Result<EstablishRouteResponse, Failure>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut g = self.slot.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = g.value.take() {
            return Poll::Ready(v);
        }
        g.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

struct LezRouteSlot {
    route_set: Arc<RouteSet>,
    current: Mutex<Option<lez_rln_module_client::Client>>,
    ended: Mutex<Option<Route>>,
}

impl LezRouteSlot {
    async fn ensure_client(self: &Arc<Self>) -> Result<lez_rln_module_client::Client, Failure> {
        if CLOSED.load(Ordering::SeqCst) {
            return Err(Failure::new(ErrorCode::NotReady, "rln_module is stopping"));
        }
        if let Some(old) = self.ended.lock().unwrap_or_else(|e| e.into_inner()).take() {
            old.release();
        }
        if let Some(c) = self.current.lock().unwrap_or_else(|e| e.into_inner()).clone() {
            return Ok(c);
        }
        let n = NEXT_RC_KEY.fetch_add(1, Ordering::Relaxed);
        let req = EstablishRouteRequest {
            request_key: BoundedText::<1, 128>::new(format!("rln-lez-{n}")).expect("short key"),
            contract: SchemaCommitment { schema_root: LEZ_CONTRACT_ROOT },
            cardinality: ProviderRequirementCardinality::Single,
            provider: None,
            access: RouteAccess { methods: None, publish_events: None, subscribe_events: None },
        };
        let slot = OneshotSlot::<Result<EstablishRouteResponse, Failure>>::new();
        let slot_tx = Arc::clone(&slot);
        let call = self.route_set.prepare_rc_typed("establish_route", &req, None, move |res| {
            slot_tx.send(res);
        })?;
        call.submit();
        let resp = RcEstablishFuture { _call: call, slot }.await?;
        if !resp.continuations.is_empty() || resp.routes.len() != 1 {
            return Err(Failure::module(format!(
                "establish_route answered {} routes and {} continuations for lez_rln_module",
                resp.routes.len(),
                resp.continuations.len()
            )));
        }
        let rec = &resp.routes[0];
        if rec.state != RouteState::Ready {
            return Err(Failure::module(format!(
                "the route to lez_rln_module is {:?}",
                rec.state
            )));
        }
        let slot_for_end = Arc::downgrade(self);
        let schema = lez_schema_cbor();
        let route = self.route_set.materialize(
            rec.route.0.as_str(),
            LEZ_CONTRACT_ROOT,
            &schema,
            Some(Box::new(move |code| {
                if let Some(s) = slot_for_end.upgrade() {
                    if let Some(c) = s.current.lock().unwrap_or_else(|e| e.into_inner()).take() {
                        *s.ended.lock().unwrap_or_else(|e| e.into_inner()) = Some(c.route().clone());
                    }
                }
                log_msg(LogLevel::Info, &format!("the route to lez_rln_module ended ({code:?})"));
            })),
        )?;
        let client = lez_rln_module_client::Client::new(route);
        if !CLOSED.load(Ordering::SeqCst) {
            *self.current.lock().unwrap_or_else(|e| e.into_inner()) = Some(client.clone());
        }
        Ok(client)
    }
}

async fn forward_to_lez(
    route_slot: Arc<LezRouteSlot>,
    target: String,
    meth: String,
    args_json: String,
    timeout_ms: Option<u64>,
    reply: logos_rust_sdk::PendingReply,
) {
    if target != LEZ_MODULE_NAME {
        tally("not_sent", &format!("{meth}/other_target"));
        reply.complete(Err(logos_rust_sdk::LogosError::Other(no_client_text(
            "rln_module has no route to it",
            &target,
        ))));
        return;
    }
    let call = match decode_lez_call(&meth, &args_json) {
        Ok(c) => c,
        Err(e) => {
            tally("not_sent", &format!("{meth}/undecodable"));
            reply.complete(Err(logos_rust_sdk::LogosError::Other(e)));
            return;
        }
    };
    let client = match route_slot.ensure_client().await {
        Ok(c) => c,
        Err(f) => {
            tally("not_sent", &format!("{meth}/no_route"));
            let why = f.message().map(str::to_owned).unwrap_or_else(|| format!("{:?}", f.code()));
            log_msg(LogLevel::Info, &format!("no route to lez_rln_module for {meth}: {why}"));
            reply.complete(Err(logos_rust_sdk::LogosError::Other(no_client_text(
                &why,
                LEZ_MODULE_NAME,
            ))));
            return;
        }
    };
    tally("sent", &meth);
    let t_opt = timeout_ms.filter(|&ms| ms > 0);
    let res = match call {
        LezCall::GetValidRoots(req) => match client.get_valid_roots_async(&req, t_opt).await {
            Ok(lez_t::GetValidRootsResponse::MapValue(v)) => shim_reply_value(v.value.as_str()),
            Ok(lez_t::GetValidRootsResponse::MapFailure(f)) => shim_reply_failure(&f.failure),
            Err(e) => shim_reply_err(&e),
        },
        LezCall::GetMerkleProofs(req) => match client.get_merkle_proofs_async(&req, t_opt).await {
            Ok(lez_t::GetMerkleProofsResponse::MapValue(v)) => shim_reply_value(v.value.as_str()),
            Ok(lez_t::GetMerkleProofsResponse::MapFailure(f)) => shim_reply_failure(&f.failure),
            Err(e) => shim_reply_err(&e),
        },
        LezCall::RegisterMember(req) => match client.register_member_async(&req, t_opt).await {
            Ok(lez_t::RegisterMemberResponse::MapValue(v)) => shim_reply_value(v.value.as_str()),
            Ok(lez_t::RegisterMemberResponse::MapFailure(f)) => shim_reply_failure(&f.failure),
            Err(e) => shim_reply_err(&e),
        },
        LezCall::GetNativeBalance(req) => {
            match client.get_native_balance_async(&req, t_opt).await {
                Ok(lez_t::GetNativeBalanceResponse::MapValue(v)) => {
                    shim_reply_value(v.value.as_str())
                }
                Ok(lez_t::GetNativeBalanceResponse::MapFailure(f)) => {
                    shim_reply_failure(&f.failure)
                }
                Err(e) => shim_reply_err(&e),
            }
        }
        LezCall::GetMembership(req) => match client.get_membership_async(&req, t_opt).await {
            Ok(lez_t::GetMembershipResponse::MapValue(v)) => shim_reply_value(v.value.as_str()),
            Ok(lez_t::GetMembershipResponse::MapFailure(f)) => shim_reply_failure(&f.failure),
            Err(e) => shim_reply_err(&e),
        },
        LezCall::GetRegistryBounds(req) => {
            match client.get_registry_bounds_async(&req, t_opt).await {
                Ok(lez_t::GetRegistryBoundsResponse::MapValue(v)) => {
                    shim_reply_value(v.value.as_str())
                }
                Ok(lez_t::GetRegistryBoundsResponse::MapFailure(f)) => {
                    shim_reply_failure(&f.failure)
                }
                Err(e) => shim_reply_err(&e),
            }
        }
        LezCall::WalletStatus(req) => match client.wallet_status_async(&req, t_opt).await {
            Ok(lez_t::WalletStatusResponse::MapValue(v)) => shim_reply_value(v.value.as_str()),
            Ok(lez_t::WalletStatusResponse::MapFailure(f)) => shim_reply_failure(&f.failure),
            Err(e) => shim_reply_err(&e),
        },
        LezCall::UseNetwork(req) => match client.use_network_async(&req, t_opt).await {
            Ok(lez_t::UseNetworkResponse::MapValue(v)) => shim_reply_value(v.value.as_str()),
            Ok(lez_t::UseNetworkResponse::MapFailure(f)) => shim_reply_failure(&f.failure),
            Err(e) => shim_reply_err(&e),
        },
        LezCall::GetFeeState(req) => match client.get_fee_state_async(&req, t_opt).await {
            Ok(lez_t::GetFeeStateResponse::MapValue(v)) => shim_reply_value(v.value.as_str()),
            Ok(lez_t::GetFeeStateResponse::MapFailure(f)) => shim_reply_failure(&f.failure),
            Err(e) => shim_reply_err(&e),
        },
        LezCall::CheckRegistry(req) => match client.check_registry_async(&req, t_opt).await {
            Ok(lez_t::CheckRegistryResponse::MapValue(v)) => shim_reply_value(v.value.as_str()),
            Ok(lez_t::CheckRegistryResponse::MapFailure(f)) => shim_reply_failure(&f.failure),
            Err(e) => shim_reply_err(&e),
        },
    };
    if res.is_err() {
        tally("send_failed", &meth);
    }
    reply.complete(res);
}

// -- lane future ------------------------------------------------------------------------------

struct LaneFuture<T> {
    slot: Arc<OneshotSlot<Result<T, Failure>>>,
    inv: Invocation,
    cancelled_fut: Pin<Box<dyn Future<Output = ()> + 'static>>,
    method: &'static str,
    cancel_on_drop: Option<Box<dyn FnOnce()>>,
}

impl<T> Future for LaneFuture<T> {
    type Output = Result<T, Failure>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if this.inv.is_cancelled() || this.cancelled_fut.as_mut().poll(cx).is_ready() {
            if let Some(c) = this.cancel_on_drop.take() {
                c();
            }
            if this.inv.is_teardown_cancelled() {
                return Poll::Ready(Err(Failure::new(
                    ErrorCode::NotReady,
                    "the module was destroyed",
                )));
            }
            return Poll::Ready(Err(Failure::new(
                ErrorCode::Cancelled,
                format!("{} was cancelled", this.method),
            )));
        }
        let mut g = this.slot.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = g.value.take() {
            this.cancel_on_drop = None;
            return Poll::Ready(v);
        }
        g.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

// -- ConfinedProvider adapter -----------------------------------------------------------------

struct RlnAdapter {
    destroying: Rc<Cell<bool>>,
    fast_lane: Arc<LanePool>,
    general_lane: Arc<LanePool>,
    route_slot: Arc<LezRouteSlot>,
}

impl RlnAdapter {
    fn invoke_lane(
        &self,
        lane: &Arc<LanePool>,
        inv: Invocation,
        meth: &'static str,
        args: Vec<serde_json::Value>,
    ) -> Pin<Box<dyn Future<Output = Result<Result<String, Refusal>, Failure>> + 'static>> {
        let destroying = self.destroying.get();
        let lane = Arc::clone(lane);
        Box::pin(async move {
            tally("arrived", meth);
            if destroying {
                tally("refused", &format!("{meth}/destroying"));
                return Ok(Err(refusal(
                    t::FailureClass::NotReady,
                    t::FailureKind::Stopping,
                    None,
                )));
            }
            let slot: Arc<OneshotSlot<Result<Result<String, Refusal>, Failure>>> =
                OneshotSlot::new();
            let slot_run = Arc::clone(&slot);
            let slot_abort = Arc::clone(&slot);
            let job_id = lane.alloc_job_id();
            let lane_for_cancel = Arc::clone(&lane);
            let inv_for_check = inv.clone();
            let submit_res = lane.submit(
                job_id,
                meth,
                &move || inv_for_check.is_cancelled(),
                None,
                Box::new(move || {
                    if CLOSED.load(Ordering::SeqCst) {
                        tally("dropped", meth);
                        slot_run.send(Ok(Err(refusal(
                            t::FailureClass::NotReady,
                            t::FailureKind::Stopping,
                            None,
                        ))));
                        return;
                    }
                    let raw = ensure_installed().and_then(|r| (r.dispatch)(meth, &args));
                    if CLOSED.load(Ordering::SeqCst) {
                        return;
                    }
                    slot_run.send(Ok(answer_of(meth, raw)));
                }),
                Box::new(move |f| {
                    if f.code() == ErrorCode::NotReady {
                        tally("dropped", meth);
                    }
                    slot_abort.send(Err(f));
                }),
            );
            match submit_res {
                Ok(()) => tally("dispatched", meth),
                Err(LaneSubmitError::Closed) => {
                    tally("refused", &format!("{meth}/closed"));
                    return Ok(Err(refusal(
                        t::FailureClass::NotReady,
                        t::FailureKind::Stopping,
                        None,
                    )));
                }
                Err(LaneSubmitError::Cancelled) => {
                    tally("refused", &format!("{meth}/cancelled"));
                    return Err(Failure::new(ErrorCode::Cancelled, format!("{meth} was cancelled")));
                }
                Err(e) => {
                    tally("refused", &format!("{meth}/submit"));
                    return Err(e.into_failure());
                }
            }
            let lane_cancel_drop = Arc::clone(&lane_for_cancel);
            let cancel_on_drop: Box<dyn FnOnce()> = Box::new(move || {
                let _ = lane_cancel_drop.cancel_queued(job_id);
            });
            let cancelled_fut = Box::pin(inv.cancelled());
            LaneFuture {
                slot,
                inv,
                cancelled_fut,
                method: meth,
                cancel_on_drop: Some(cancel_on_drop),
            }
            .await
        })
    }
}

macro_rules! rln_resp {
    ($ans:expr, $Resp:ident, $MapVal:ident, $MapFail:ident, $Max:literal) => {
        match $ans {
            Ok(s) => match BoundedText::<1, $Max>::new(s) {
                Ok(v) => Ok(t::$Resp::MapValue(t::$MapVal { value: v })),
                Err(_) => Ok(t::$Resp::MapFailure(t::$MapFail {
                    failure: to_rln_failure(refusal(
                        t::FailureClass::Permanent,
                        t::FailureKind::TooLarge,
                        None,
                    )),
                })),
            },
            Err(r) => Ok(t::$Resp::MapFailure(t::$MapFail { failure: to_rln_failure(r) })),
        }
    };
}

impl ConfinedProvider for RlnAdapter {
    fn init(init: ConfinedModuleInit, config: Configuration) -> Result<Self, Failure> {
        let Some(state_dir_str) = init.state_dir.clone() else {
            return Err(Failure::module("rln_module needs a state directory"));
        };
        let settings = settings_of(&config).map_err(|e| {
            Failure::new(ErrorCode::InvalidParams, format!("rln_module's configuration: {e}"))
        })?;
        set_log_level(settings.log_level);

        if let Some(var) = crate_environment_set() {
            return Err(Failure::module(format!(
                "rln_module: the environment sets {var}, which would turn the crate's keystore \
                 auto-unlock off; the Module Host's allow-list keeps it out (Q7 (a))"
            )));
        }

        let route_set = Arc::new(RouteSet::new_confined(&init.services)?);

        if STARTED.swap(true, Ordering::SeqCst) {
            route_set.close();
            return Err(Failure::module(
                "rln_module has already started in this process: one instance per process \
                 lifetime (G111)",
            ));
        }
        CLOSED.store(false, Ordering::SeqCst);

        let ctx = RustModuleContext {
            module_path: String::new(),
            instance_id: String::new(),
            instance_persistence_path: state_dir_str.clone(),
        };
        *CONTEXT.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctx.clone());
        *EVENT_SERVICES.lock().unwrap_or_else(|e| e.into_inner()) = Some(init.services.clone());

        let route_slot = Arc::new(LezRouteSlot {
            route_set: Arc::clone(&route_set),
            current: Mutex::new(None),
            ended: Mutex::new(None),
        });

        let poster = init.services.poster();
        let rs_for_transport = Arc::clone(&route_slot);
        logos_rust_sdk::install_transport(Arc::new(
            move |target, method, args, timeout_ms, reply| {
                if CLOSED.load(Ordering::SeqCst) {
                    tally("refused_out", &format!("{method}/closed"));
                    reply.complete(Err(logos_rust_sdk::LogosError::ChannelClosed));
                    return;
                }
                let t_owned = target.to_owned();
                let m_owned = method.to_owned();
                let a_owned = args.to_string();
                let rs = Arc::clone(&rs_for_transport);
                let reply_cell = Arc::new(Mutex::new(Some(reply)));
                let reply_for_task = Arc::clone(&reply_cell);
                let posted = poster.post(move || {
                    spawn_local(async move {
                        let Some(r) = reply_for_task.lock().unwrap_or_else(|e| e.into_inner()).take()
                        else {
                            return;
                        };
                        forward_to_lez(rs, t_owned, m_owned, a_owned, timeout_ms, r).await;
                    });
                });
                if !posted {
                    tally("refused_out", &format!("{method}/closed"));
                    if let Some(r) = reply_cell.lock().unwrap_or_else(|e| e.into_inner()).take() {
                        r.complete(Err(logos_rust_sdk::LogosError::ChannelClosed));
                    }
                    return;
                }
                tally("posted_out", method);
            },
        ));

        // Both lanes use DestroyPolicy::Detach (declared exception, stepSDK-plan §3.3).
        let fast_lane = init.services.add_lane(LaneConfig {
            name: "rln-fast".into(),
            workers: FAST_WORKERS,
            queue_bound: 256,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Detach,
        });
        let general_lane = init.services.add_lane(LaneConfig {
            name: "rln-general".into(),
            workers: GENERAL_WORKERS,
            queue_bound: 256,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Detach,
        });

        let start_cfg = settings.start_config.clone();
        let (tx, rx) = mpsc::channel::<String>();
        std::thread::Builder::new()
            .name("lcn-rln-ready".into())
            .spawn(move || {
                let started = (|| -> Option<String> {
                    let r = ensure_installed()?;
                    (r.ready)(&ctx);
                    (r.dispatch)("start", &[serde_json::Value::from(start_cfg)])
                        .map(|v| v.to_string())
                })();
                let _ = tx.send(started.unwrap_or_default());
            })
            .map_err(|e| Failure::module(format!("rln_module: spawn ready thread: {e}")))?;

        let start_text = match rx.recv_timeout(Duration::from_millis(READY_TIMEOUT_MS)) {
            Ok(s) => s,
            Err(_) => {
                CLOSED.store(true, Ordering::SeqCst);
                *EVENT_SERVICES.lock().unwrap_or_else(|e| e.into_inner()) = None;
                logos_rust_sdk::shutdown_transport();
                route_set.close();
                return Err(Failure::module(format!(
                    "rln_module: the crate's on_context_ready and start did not return within \
                     {READY_TIMEOUT_MS} ms"
                )));
            }
        };

        if let Err(e) = check_started(&start_text, &config) {
            CLOSED.store(true, Ordering::SeqCst);
            *EVENT_SERVICES.lock().unwrap_or_else(|e| e.into_inner()) = None;
            logos_rust_sdk::shutdown_transport();
            if let Some(r) = ensure_installed() {
                let _ = (r.dispatch)("stop", &[]);
                let _ = (r.unload)();
            }
            fast_lane.close_and_join();
            general_lane.close_and_join();
            route_set.close();
            return Err(Failure::new(ErrorCode::InvalidParams, format!("rln_module: {e}")));
        }

        let reg_count = config.registries.as_ref().map(|v| v.len()).unwrap_or(0);
        log_msg(
            LogLevel::Info,
            &format!(
                "started; state directory {}, provision {}, registries {}",
                state_dir_str, config.provision, reg_count
            ),
        );

        Ok(RlnAdapter {
            destroying: Rc::new(Cell::new(false)),
            fast_lane,
            general_lane,
            route_slot,
        })
    }

    fn destroy(&self) {
        self.destroying.set(true);
        CLOSED.store(true, Ordering::SeqCst);
        *EVENT_SERVICES.lock().unwrap_or_else(|e| e.into_inner()) = None;
        // Fable's order:
        // 1. Fail outbound calls immediately (ChannelClosed) so crate workers wake.
        logos_rust_sdk::shutdown_transport();
        // 2. Stop the crate and run about_to_unload.
        if let Some(r) = ensure_installed() {
            let _ = (r.dispatch)("stop", &[]);
            let _ = (r.unload)();
        }
        // 3. Close both lanes and wait up to SHUTDOWN_WAIT_MS for running handlers.
        self.fast_lane.close_and_join();
        self.general_lane.close_and_join();
        let deadline = Instant::now() + Duration::from_millis(SHUTDOWN_WAIT_MS);
        while (self.fast_lane.running_jobs() + self.general_lane.running_jobs()) > 0
            && Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(2));
        }
        let left = self.fast_lane.running_jobs() + self.general_lane.running_jobs();
        // 4. Release routes.
        let _ = self.route_slot.current.lock().unwrap_or_else(|e| e.into_inner()).take();
        let _ = self.route_slot.ended.lock().unwrap_or_else(|e| e.into_inner()).take();
        self.route_slot.route_set.close();
        log_msg(
            LogLevel::Info,
            &format!("destroyed; lane workers still in a handler: {left}; census {}", census_json()),
        );
    }

    fn unlock_keystore(
        self: Rc<Self>,
        inv: Invocation,
        request: Sensitive<t::UnlockKeystoreRequest>,
    ) -> Pin<Box<dyn Future<Output = Result<t::UnlockKeystoreResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "unlock_keystore",
            vec![serde_json::Value::from(request.expose().password.as_str())],
        );
        drop(request);
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                UnlockKeystoreResponse,
                UnlockKeystoreResponse_MapValue,
                UnlockKeystoreResponse_MapFailure,
                4096
            )
        })
    }

    fn lock_keystore(
        self: Rc<Self>,
        inv: Invocation,
        _request: t::LockKeystoreRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::LockKeystoreResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(&self.general_lane, inv, "lock_keystore", Vec::new());
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                LockKeystoreResponse,
                LockKeystoreResponse_MapValue,
                LockKeystoreResponse_MapFailure,
                4096
            )
        })
    }

    fn unlock_keystore_auto(
        self: Rc<Self>,
        inv: Invocation,
        _request: t::UnlockKeystoreAutoRequest,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<Sensitive<t::UnlockKeystoreAutoResponse>, Failure>> + 'static,
        >,
    > {
        let fut = self.invoke_lane(&self.general_lane, inv, "unlock_keystore_auto", Vec::new());
        Box::pin(async move {
            let ans = fut.await?;
            let resp = rln_resp!(
                ans,
                UnlockKeystoreAutoResponse,
                UnlockKeystoreAutoResponse_MapValue,
                UnlockKeystoreAutoResponse_MapFailure,
                4096
            )?;
            Ok(Sensitive::new(resp))
        })
    }

    fn remember_keystore_password(
        self: Rc<Self>,
        inv: Invocation,
        _request: t::RememberKeystorePasswordRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::RememberKeystorePasswordResponse, Failure>> + 'static>>
    {
        let fut =
            self.invoke_lane(&self.general_lane, inv, "remember_keystore_password", Vec::new());
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                RememberKeystorePasswordResponse,
                RememberKeystorePasswordResponse_MapValue,
                RememberKeystorePasswordResponse_MapFailure,
                4096
            )
        })
    }

    fn register_membership(
        self: Rc<Self>,
        inv: Invocation,
        request: t::RegisterMembershipRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::RegisterMembershipResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "register_membership",
            vec![
                serde_json::Value::from(request.registry_id.0.as_str()),
                serde_json::Value::from(request.rln_identifier_hex.0.as_str()),
                serde_json::Value::from(request.options_json.as_str()),
            ],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                RegisterMembershipResponse,
                RegisterMembershipResponse_MapValue,
                RegisterMembershipResponse_MapFailure,
                16384
            )
        })
    }

    fn get_membership_state(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetMembershipStateRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetMembershipStateResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_membership_state",
            vec![
                serde_json::Value::from(request.registry_id.0.as_str()),
                serde_json::Value::from(request.rln_identifier_hex.0.as_str()),
            ],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                GetMembershipStateResponse,
                GetMembershipStateResponse_MapValue,
                GetMembershipStateResponse_MapFailure,
                4096
            )
        })
    }

    fn get_memberships(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetMembershipsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetMembershipsResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_memberships",
            vec![serde_json::Value::from(request.registry_id.0.as_str())],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                GetMembershipsResponse,
                GetMembershipsResponse_MapValue,
                GetMembershipsResponse_MapFailure,
                1048576
            )
        })
    }

    fn select_membership(
        self: Rc<Self>,
        inv: Invocation,
        request: t::SelectMembershipRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::SelectMembershipResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "select_membership",
            vec![
                serde_json::Value::from(request.registry_id.0.as_str()),
                serde_json::Value::from(request.rln_identifier_hex.0.as_str()),
                serde_json::Value::from(request.selector_json.as_str()),
            ],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                SelectMembershipResponse,
                SelectMembershipResponse_MapValue,
                SelectMembershipResponse_MapFailure,
                16384
            )
        })
    }

    fn get_merkle_proof(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetMerkleProofRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetMerkleProofResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_merkle_proof",
            vec![
                serde_json::Value::from(request.registry_id.0.as_str()),
                serde_json::Value::from(request.leaf_index),
            ],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                GetMerkleProofResponse,
                GetMerkleProofResponse_MapValue,
                GetMerkleProofResponse_MapFailure,
                262144
            )
        })
    }

    fn get_valid_roots(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetValidRootsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetValidRootsResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_valid_roots",
            vec![serde_json::Value::from(request.registry_id.0.as_str())],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                GetValidRootsResponse,
                GetValidRootsResponse_MapValue,
                GetValidRootsResponse_MapFailure,
                65536
            )
        })
    }

    fn generate_proof(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GenerateProofRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GenerateProofResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "generate_proof",
            vec![
                serde_json::Value::from(request.registry_id.0.as_str()),
                serde_json::Value::from(request.rln_identifier_hex.0.as_str()),
                serde_json::Value::from(request.signal_hex.as_str()),
                serde_json::Value::from(request.timestamp.0.as_str()),
            ],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                GenerateProofResponse,
                GenerateProofResponse_MapValue,
                GenerateProofResponse_MapFailure,
                16384
            )
        })
    }

    fn validate_proof(
        self: Rc<Self>,
        inv: Invocation,
        request: t::ValidateProofRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::ValidateProofResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.fast_lane,
            inv,
            "validate_proof",
            vec![
                serde_json::Value::from(request.registry_id.0.as_str()),
                serde_json::Value::from(request.rln_identifier_hex.0.as_str()),
                serde_json::Value::from(request.signal_hex.as_str()),
                serde_json::Value::from(request.timestamp.0.as_str()),
                serde_json::Value::from(request.proof_json.as_str()),
            ],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                ValidateProofResponse,
                ValidateProofResponse_MapValue,
                ValidateProofResponse_MapFailure,
                16384
            )
        })
    }

    fn get_epoch_quota(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetEpochQuotaRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetEpochQuotaResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            &self.fast_lane,
            inv,
            "get_epoch_quota",
            vec![
                serde_json::Value::from(request.registry_id.0.as_str()),
                serde_json::Value::from(request.rln_identifier_hex.0.as_str()),
                serde_json::Value::from(request.timestamp.0.as_str()),
            ],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                GetEpochQuotaResponse,
                GetEpochQuotaResponse_MapValue,
                GetEpochQuotaResponse_MapFailure,
                4096
            )
        })
    }

    fn get_registry_parameters(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetRegistryParametersRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetRegistryParametersResponse, Failure>> + 'static>>
    {
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_registry_parameters",
            vec![
                serde_json::Value::from(request.registry_id.0.as_str()),
                serde_json::Value::from(request.rln_identifier_hex.0.as_str()),
            ],
        );
        Box::pin(async move {
            let ans = fut.await?;
            rln_resp!(
                ans,
                GetRegistryParametersResponse,
                GetRegistryParametersResponse_MapValue,
                GetRegistryParametersResponse_MapFailure,
                4096
            )
        })
    }
}

// -- the dependency client (kept verbatim for the unchanged upstream crate) -------------------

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
