// rln_module's native Logos Core Rust SDK integration (stepSDK-plan §7.3 Offer 1).
//
// Exports `logos_rln_module_MODULE_*` and `logos_rln_module_CALL_*` (including
// `_MODULE_async_api`) directly from this `cdylib` crate via `::logos_sdk`, and
// routes outbound calls to `lez_rln_module` via `logos_sdk::consumer::RouteSet` +
// the generated `lez_rln_module_client::Client` — zero stand-in `logos-rust-sdk`
// crate, zero LIDL trait, and zero Nim kit.

#[allow(unsafe_code, warnings)]
#[path = "generated/rln_module_types.rs"]
mod rln_module_types;
#[allow(unsafe_code, warnings)]
#[path = "generated/rln_module_provider.rs"]
mod rln_module_provider;
#[allow(unsafe_code, warnings)]
#[path = "generated/rln_module_module.rs"]
mod rln_module_module;
#[allow(unsafe_code, warnings)]
#[path = "generated/lez_rln_module_types.rs"]
mod lez_rln_module_types;
#[allow(unsafe_code, warnings)]
#[path = "generated/lez_rln_module_client.rs"]
mod lez_rln_module_client;

/// Bridges exported C ABI symbols (including `_MODULE_async_api`) to `logos-sdk`'s confined runtime.
type Hooks = ::logos_sdk::async_provider::ConfinedHooks<
    rln_module_provider::ConfinedRuntime<RlnAdapter>,
>;

use ::logos_sdk as sdk;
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
use sdk::wipe::{Sensitive, Wipe};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::future::Future;
use std::io::Write;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex, Weak};
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

const FAST_WORKERS: usize = 2;
const GENERAL_WORKERS: usize = 4;
const READY_TIMEOUT_MS: u64 = 10_000;
const SHUTDOWN_WAIT_MS: u64 = 200;
const MAX_MESSAGE: usize = 1024;

/// `lez_rln_module`'s contract root (matching `lez_rln_module_module.rs` `CALL_SURFACE`).
const LEZ_CONTRACT_ROOT: [u8; 32] = [
    0x06, 0xb2, 0x80, 0x59, 0x38, 0x3f, 0xcd, 0xde, 0x7c, 0x29, 0x84, 0xb9, 0x45, 0xeb, 0x73, 0xf7,
    0x63, 0x9e, 0x7e, 0x2e, 0xfe, 0x6f, 0x7f, 0x70, 0x55, 0xf6, 0xce, 0x0f, 0xe9, 0x73, 0xb8, 0x6c,
];

const LEZ_CONTRACT_CDDL: &str = include_str!("generated/lez_rln_module.cddl");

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

/// Zeroes every string of `v`, then leaves it null. Object keys are the crate's own names.
fn wipe_json(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::String(s) => s.wipe(),
        serde_json::Value::Array(a) => a.iter_mut().for_each(wipe_json),
        serde_json::Value::Object(m) => m.values_mut().for_each(wipe_json),
        _ => {}
    }
    *v = serde_json::Value::Null;
}

/// A crate reply, zeroed when dropped: `unlock_keystore_auto`'s may hold the store's password,
/// and a call that is cancelled or stopped drops its reply unread (INTERFACE §1.4.1).
struct Reply(serde_json::Value);

impl Reply {
    fn take(mut self) -> serde_json::Value {
        std::mem::take(&mut self.0)
    }
}

impl Drop for Reply {
    fn drop(&mut self) {
        wipe_json(&mut self.0);
    }
}

/// `crate::reply` for a reply that may hold a secret: the text is written into one buffer that
/// does not grow, and the value is zeroed.
pub(crate) fn marked_reply(result: Result<serde_json::Value, crate::ApiError>) -> String {
    let Ok(value) = result else { return crate::reply(result) };
    let value = Reply(value);
    let mut text = Vec::with_capacity(8192);
    if serde_json::to_writer(&mut text, &value.0).is_err() {
        text.wipe();
        return crate::reply(Err(crate::ApiError::internal("serialize reply")));
    }
    String::from_utf8(text).unwrap_or_default()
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

// -- events -----------------------------------------------------------------------------------

static CLOSED: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);
static EVENT_SERVICES: Mutex<Option<ConfinedServices>> = Mutex::new(None);

/// The instance's failure state (mobile plan M2.3, Fable's condition 1), for a panic the crate
/// catches on a thread of its own. Built to abort (the desktop's `release`), the crate catches none.
#[cfg(panic = "unwind")]
pub(crate) static FAIL_STATE: std::sync::OnceLock<Arc<sdk::panic::FailState>> =
    std::sync::OnceLock::new();

/// Fails this instance for a panic the crate caught on one of its threads, `what` naming the work,
/// as the SDK fails it for one in a call: every later call answers MODULE_ERROR, and the first
/// failure is reported (MODULE-KIT §6). Before `init` there is no instance to fail.
#[cfg(panic = "unwind")]
pub(crate) fn fail_instance(what: &str) {
    if let Some(state) = FAIL_STATE.get() {
        let _ = state.fail(sdk::panic::panic_message(what));
    }
}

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
    CRATE_ENV.into_iter().find(|name| std::env::var_os(name).is_some())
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

/// The text of one reply. `Sensitive` zeroes it on every path that does not return it.
type AnswerText = Sensitive<String>;

fn tstr_answer(text: AnswerText, bound: usize) -> Result<AnswerText, Refusal> {
    let doc = match serde_json::from_str::<serde_json::Value>(text.expose()).map(Reply) {
        Ok(v) if v.0.is_object() => v,
        _ => return Err(malformed("the crate's reply is not one JSON object")),
    };
    if let Some(e) = doc.0.get("error") {
        let Some(r) = typed_error(e) else {
            return Err(malformed("the crate's in-band error is not its typed object"));
        };
        return Err(r);
    }
    let len = text.expose().len();
    if len > bound {
        return Err(refusal(
            t::FailureClass::Permanent,
            t::FailureKind::TooLarge,
            Some(format!("{len} bytes")),
        ));
    }
    Ok(text)
}

fn result_answer(text: String, bound: usize) -> Result<AnswerText, Refusal> {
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
        return Ok(Sensitive::new(text));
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

fn answer_of(meth: &str, raw: Option<Reply>) -> Result<AnswerText, Refusal> {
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
        Dialect::Tstr => match outer.take() {
            serde_json::Value::String(s) => tstr_answer(Sensitive::new(s), bound),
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
            let outer = outer.take();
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

pub(crate) enum LezOp {
    GetValidRoots {
        rln_account_id_hex: String,
    },
    GetMerkleProofs {
        config_account_id: String,
        leaf_indices_json: String,
    },
    RegisterMember {
        config_account_id: String,
        payer_account_id: String,
        id_commitment_hex: String,
        rate_limit: i64,
    },
    GetNativeBalance {
        account_id: String,
    },
    GetMembership {
        config_account_id: String,
        id_commitment_hex: String,
    },
    GetRegistryBounds {
        config_account_id: String,
    },
    WalletStatus,
    UseNetwork {
        reference: String,
    },
    GetFeeState,
    CheckRegistry {
        config_account_id: String,
    },
}

impl LezOp {
    pub(crate) fn method_name(&self) -> &'static str {
        match self {
            LezOp::GetValidRoots { .. } => "get_valid_roots",
            LezOp::GetMerkleProofs { .. } => "get_merkle_proofs",
            LezOp::RegisterMember { .. } => "register_member",
            LezOp::GetNativeBalance { .. } => "get_native_balance",
            LezOp::GetMembership { .. } => "get_membership",
            LezOp::GetRegistryBounds { .. } => "get_registry_bounds",
            LezOp::WalletStatus => "wallet_status",
            LezOp::UseNetwork { .. } => "use_network",
            LezOp::GetFeeState => "get_fee_state",
            LezOp::CheckRegistry { .. } => "check_registry",
        }
    }
}

pub(crate) type LezDone = Box<dyn FnOnce(Result<String, String>) + Send + 'static>;
pub(crate) type LezDispatchFn = Arc<dyn Fn(LezOp, Duration, LezDone) + Send + Sync + 'static>;

static LEZ_DISPATCH: Mutex<Option<LezDispatchFn>> = Mutex::new(None);

/// One outbound call's completion, taken by whatever ends the call first.
type Waiting = Mutex<Option<LezDone>>;

/// The outbound calls that are still waiting.
static OUTSTANDING: Mutex<Vec<Weak<Waiting>>> = Mutex::new(Vec::new());

fn finish(waiting: &Waiting, r: Result<String, String>) {
    let done = waiting.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(done) = done {
        done(r);
    }
}

/// `_destroy` fails every outbound call still waiting, so that the crate's workers wake (G554).
/// `CLOSED` is set before: a call made from here on sees it.
fn fail_outstanding() {
    let all = std::mem::take(&mut *OUTSTANDING.lock().unwrap_or_else(|e| e.into_inner()));
    for waiting in all.iter().filter_map(Weak::upgrade) {
        finish(&waiting, Err("channel closed".to_owned()));
    }
}

/// Stands in for the route to lez_rln_module. `None` takes it away.
#[cfg(test)]
pub(crate) fn set_lez_dispatch_for_test(dispatch: Option<LezDispatchFn>) {
    *LEZ_DISPATCH.lock().unwrap_or_else(|e| e.into_inner()) = dispatch;
}

pub(crate) fn call_lez_async(op: LezOp, timeout: Duration, done: LezDone) {
    let f = LEZ_DISPATCH.lock().unwrap_or_else(|e| e.into_inner()).clone();
    match f {
        Some(dispatch) => dispatch(op, timeout, done),
        None => done(Err("no active route to lez_rln_module".to_owned())),
    }
}

fn build_lez_call(op: LezOp) -> Result<LezCall, String> {
    let acct = |s: String| -> Result<lez_t::AccountRef, String> {
        BoundedText::<0, 128>::new(s)
            .map(lez_t::AccountRef)
            .map_err(|_| "account_ref out of bounds".to_owned())
    };
    match op {
        LezOp::GetValidRoots { rln_account_id_hex } => {
            Ok(LezCall::GetValidRoots(lez_t::GetValidRootsRequest {
                rln_account_id_hex: acct(rln_account_id_hex)?,
            }))
        }
        LezOp::GetMerkleProofs { config_account_id, leaf_indices_json } => {
            let leaf_indices_json = BoundedText::<2, 65536>::new(leaf_indices_json)
                .map_err(|_| "leaf_indices_json out of bounds".to_owned())?;
            Ok(LezCall::GetMerkleProofs(lez_t::GetMerkleProofsRequest {
                config_account_id: acct(config_account_id)?,
                leaf_indices_json,
            }))
        }
        LezOp::RegisterMember {
            config_account_id,
            payer_account_id,
            id_commitment_hex,
            rate_limit,
        } => {
            let id_commitment_hex = BoundedText::<0, 128>::new(id_commitment_hex)
                .map_err(|_| "id_commitment_hex out of bounds".to_owned())?;
            Ok(LezCall::RegisterMember(lez_t::RegisterMemberRequest {
                config_account_id: acct(config_account_id)?,
                payer_account_id: acct(payer_account_id)?,
                id_commitment_hex,
                rate_limit,
            }))
        }
        LezOp::GetNativeBalance { account_id } => {
            Ok(LezCall::GetNativeBalance(lez_t::GetNativeBalanceRequest {
                account_id: acct(account_id)?,
            }))
        }
        LezOp::GetMembership { config_account_id, id_commitment_hex } => {
            let id_commitment_hex = BoundedText::<0, 128>::new(id_commitment_hex)
                .map_err(|_| "id_commitment_hex out of bounds".to_owned())?;
            Ok(LezCall::GetMembership(lez_t::GetMembershipRequest {
                config_account_id: acct(config_account_id)?,
                id_commitment_hex,
            }))
        }
        LezOp::GetRegistryBounds { config_account_id } => {
            Ok(LezCall::GetRegistryBounds(lez_t::GetRegistryBoundsRequest {
                config_account_id: acct(config_account_id)?,
            }))
        }
        LezOp::WalletStatus => Ok(LezCall::WalletStatus(lez_t::WalletStatusRequest {})),
        LezOp::UseNetwork { reference } => {
            let reference = BoundedText::<0, 128>::new(reference)
                .map_err(|_| "reference out of bounds".to_owned())?;
            Ok(LezCall::UseNetwork(lez_t::UseNetworkRequest { reference }))
        }
        LezOp::GetFeeState => Ok(LezCall::GetFeeState(lez_t::GetFeeStateRequest {})),
        LezOp::CheckRegistry { config_account_id } => {
            Ok(LezCall::CheckRegistry(lez_t::CheckRegistryRequest {
                config_account_id: acct(config_account_id)?,
            }))
        }
    }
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

fn lez_reply_value(val: &str) -> Result<String, String> {
    Ok(val.to_owned())
}

fn lez_reply_failure(f: &lez_t::Failure) -> Result<String, String> {
    Ok(lez_sibling_text(f))
}

fn lez_reply_err(f: &Failure) -> Result<String, String> {
    Err(format!("{:?}: {}", f.code(), f.message().unwrap_or("")))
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
    op: LezOp,
    timeout_ms: Option<u64>,
    done: LezDone,
) {
    let meth = op.method_name();
    let call = match build_lez_call(op) {
        Ok(c) => c,
        Err(e) => {
            tally("not_sent", &format!("{meth}/undecodable"));
            done(Err(e));
            return;
        }
    };
    let client = match route_slot.ensure_client().await {
        Ok(c) => c,
        Err(f) => {
            tally("not_sent", &format!("{meth}/no_route"));
            let why = f.message().map(str::to_owned).unwrap_or_else(|| format!("{:?}", f.code()));
            log_msg(LogLevel::Info, &format!("no route to lez_rln_module for {meth}: {why}"));
            done(Err(why));
            return;
        }
    };
    tally("sent", meth);
    let t_opt = timeout_ms.filter(|&ms| ms > 0);
    let res = match call {
        LezCall::GetValidRoots(req) => match client.get_valid_roots_async(&req, t_opt).await {
            Ok(lez_t::GetValidRootsResponse::MapValue(v)) => lez_reply_value(v.value.as_str()),
            Ok(lez_t::GetValidRootsResponse::MapFailure(f)) => lez_reply_failure(&f.failure),
            Err(e) => lez_reply_err(&e),
        },
        LezCall::GetMerkleProofs(req) => match client.get_merkle_proofs_async(&req, t_opt).await {
            Ok(lez_t::GetMerkleProofsResponse::MapValue(v)) => lez_reply_value(v.value.as_str()),
            Ok(lez_t::GetMerkleProofsResponse::MapFailure(f)) => lez_reply_failure(&f.failure),
            Err(e) => lez_reply_err(&e),
        },
        LezCall::RegisterMember(req) => match client.register_member_async(&req, t_opt).await {
            Ok(lez_t::RegisterMemberResponse::MapValue(v)) => lez_reply_value(v.value.as_str()),
            Ok(lez_t::RegisterMemberResponse::MapFailure(f)) => lez_reply_failure(&f.failure),
            Err(e) => lez_reply_err(&e),
        },
        LezCall::GetNativeBalance(req) => {
            match client.get_native_balance_async(&req, t_opt).await {
                Ok(lez_t::GetNativeBalanceResponse::MapValue(v)) => {
                    lez_reply_value(v.value.as_str())
                }
                Ok(lez_t::GetNativeBalanceResponse::MapFailure(f)) => {
                    lez_reply_failure(&f.failure)
                }
                Err(e) => lez_reply_err(&e),
            }
        }
        LezCall::GetMembership(req) => match client.get_membership_async(&req, t_opt).await {
            Ok(lez_t::GetMembershipResponse::MapValue(v)) => lez_reply_value(v.value.as_str()),
            Ok(lez_t::GetMembershipResponse::MapFailure(f)) => lez_reply_failure(&f.failure),
            Err(e) => lez_reply_err(&e),
        },
        LezCall::GetRegistryBounds(req) => {
            match client.get_registry_bounds_async(&req, t_opt).await {
                Ok(lez_t::GetRegistryBoundsResponse::MapValue(v)) => {
                    lez_reply_value(v.value.as_str())
                }
                Ok(lez_t::GetRegistryBoundsResponse::MapFailure(f)) => {
                    lez_reply_failure(&f.failure)
                }
                Err(e) => lez_reply_err(&e),
            }
        }
        LezCall::WalletStatus(req) => match client.wallet_status_async(&req, t_opt).await {
            Ok(lez_t::WalletStatusResponse::MapValue(v)) => lez_reply_value(v.value.as_str()),
            Ok(lez_t::WalletStatusResponse::MapFailure(f)) => lez_reply_failure(&f.failure),
            Err(e) => lez_reply_err(&e),
        },
        LezCall::UseNetwork(req) => match client.use_network_async(&req, t_opt).await {
            Ok(lez_t::UseNetworkResponse::MapValue(v)) => lez_reply_value(v.value.as_str()),
            Ok(lez_t::UseNetworkResponse::MapFailure(f)) => lez_reply_failure(&f.failure),
            Err(e) => lez_reply_err(&e),
        },
        LezCall::GetFeeState(req) => match client.get_fee_state_async(&req, t_opt).await {
            Ok(lez_t::GetFeeStateResponse::MapValue(v)) => lez_reply_value(v.value.as_str()),
            Ok(lez_t::GetFeeStateResponse::MapFailure(f)) => lez_reply_failure(&f.failure),
            Err(e) => lez_reply_err(&e),
        },
        LezCall::CheckRegistry(req) => match client.check_registry_async(&req, t_opt).await {
            Ok(lez_t::CheckRegistryResponse::MapValue(v)) => lez_reply_value(v.value.as_str()),
            Ok(lez_t::CheckRegistryResponse::MapFailure(f)) => lez_reply_failure(&f.failure),
            Err(e) => lez_reply_err(&e),
        },
    };
    if res.is_err() {
        tally("send_failed", meth);
    }
    done(res);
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

/// What a lane answers: the crate's answer or refusal, or the invocation's own failure.
type LaneAnswer = Result<Result<AnswerText, Refusal>, Failure>;

struct RlnAdapter {
    imp: Arc<crate::LogosRlnModuleImpl>,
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
        work: Box<dyn FnOnce(&crate::LogosRlnModuleImpl) -> serde_json::Value + Send + 'static>,
    ) -> Pin<Box<dyn Future<Output = LaneAnswer> + 'static>> {
        let destroying = self.destroying.get();
        let lane = Arc::clone(lane);
        let imp = Arc::clone(&self.imp);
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
            let slot: Arc<OneshotSlot<LaneAnswer>> = OneshotSlot::new();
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
                    tally("entered", meth);
                    let raw = Some(Reply(work(&imp)));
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
            // The length was checked against the same bound, so the text moves into the response.
            Ok(s) => match BoundedText::<1, $Max>::new(s.into_inner()) {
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

/// Gives the SDK's panic hook the whole library (MODULE-KIT §6). On the desktop the crate aborts on
/// a panic (Cargo.toml's `release`), so the hook is the only code that runs for one; a phone's
/// `mobile` profile unwinds, and the crate's threads are not the SDK's. Either way, from the first
/// call on, no panic of this library prints its message, on any thread.
fn quiet_panics() {
    sdk::panic::reinstall_panic_hook(sdk::panic::HookScope::WholeLibrary);
}

impl ConfinedProvider for RlnAdapter {
    fn init(init: ConfinedModuleInit, config: Configuration) -> Result<Self, Failure> {
        // Call 1 of 2: before the crate's start, which runs on the ready thread during the wait.
        quiet_panics();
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
        *EVENT_SERVICES.lock().unwrap_or_else(|e| e.into_inner()) = Some(init.services.clone());
        #[cfg(panic = "unwind")]
        let _ = FAIL_STATE.set(Arc::clone(init.services.fail_state()));

        let route_slot = Arc::new(LezRouteSlot {
            route_set: Arc::clone(&route_set),
            current: Mutex::new(None),
            ended: Mutex::new(None),
        });

        let poster = init.services.poster();
        let rs_for_transport = Arc::clone(&route_slot);
        *LEZ_DISPATCH.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(
            move |op: LezOp, timeout: Duration, done: LezDone| {
                let meth = op.method_name();
                let waiting: Arc<Waiting> = Arc::new(Mutex::new(Some(done)));
                {
                    let mut all = OUTSTANDING.lock().unwrap_or_else(|e| e.into_inner());
                    all.retain(|w| w.strong_count() > 0);
                    all.push(Arc::downgrade(&waiting));
                }
                if CLOSED.load(Ordering::SeqCst) {
                    tally("refused_out", &format!("{meth}/closed"));
                    finish(&waiting, Err("channel closed".to_owned()));
                    return;
                }
                let timeout_ms = u64::try_from(timeout.as_millis()).ok().filter(|&ms| ms > 0);
                let rs = Arc::clone(&rs_for_transport);
                let for_task = Arc::clone(&waiting);
                let posted = poster.post(move || {
                    spawn_local(forward_to_lez(
                        rs,
                        op,
                        timeout_ms,
                        Box::new(move |r| finish(&for_task, r)),
                    ));
                });
                if !posted {
                    tally("refused_out", &format!("{meth}/closed"));
                    finish(&waiting, Err("channel closed".to_owned()));
                    return;
                }
                tally("posted_out", meth);
            },
        ));

        // Both lanes use DestroyPolicy::Detach (declared exception, stepSDK-plan §3.3). When one
        // does not start, the SDK joins those that did, and init undoes what it set up above, as
        // on a timeout below.
        let lanes = init
            .services
            .add_lane(LaneConfig {
                name: "rln-fast".into(),
                workers: FAST_WORKERS,
                queue_bound: 256,
                on_full: FullQueuePolicy::Wait,
                on_destroy: DestroyPolicy::Detach,
            })
            .and_then(|fast| {
                let general = init.services.add_lane(LaneConfig {
                    name: "rln-general".into(),
                    workers: GENERAL_WORKERS,
                    queue_bound: 256,
                    on_full: FullQueuePolicy::Wait,
                    on_destroy: DestroyPolicy::Detach,
                })?;
                Ok((fast, general))
            });
        let (fast_lane, general_lane) = match lanes {
            Ok(lanes) => lanes,
            Err(failure) => {
                CLOSED.store(true, Ordering::SeqCst);
                *EVENT_SERVICES.lock().unwrap_or_else(|e| e.into_inner()) = None;
                *LEZ_DISPATCH.lock().unwrap_or_else(|e| e.into_inner()) = None;
                route_set.close();
                return Err(failure);
            }
        };

        let imp = Arc::new(crate::LogosRlnModuleImpl::default());
        let imp_ready = Arc::clone(&imp);
        let ready_dir = state_dir_str.clone();
        let start_cfg = settings.start_config.clone();
        let (tx, rx) = mpsc::channel::<String>();
        std::thread::Builder::new()
            .name("lcn-rln-ready".into())
            .spawn(move || {
                imp_ready.on_context_ready(&ready_dir);
                tally("entered", "start");
                let started = result_reply(imp_ready.start(start_cfg)).to_string();
                let _ = tx.send(started);
            })
            .map_err(|e| Failure::module(format!("rln_module: spawn ready thread: {e}")))?;

        let started = rx.recv_timeout(Duration::from_millis(READY_TIMEOUT_MS));
        // Call 2 of 2, the kit's place (MODULE-KIT §6): after the start, which could set a hook.
        quiet_panics();
        let start_text = match started {
            Ok(s) => s,
            Err(_) => {
                CLOSED.store(true, Ordering::SeqCst);
                *EVENT_SERVICES.lock().unwrap_or_else(|e| e.into_inner()) = None;
                *LEZ_DISPATCH.lock().unwrap_or_else(|e| e.into_inner()) = None;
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
            *LEZ_DISPATCH.lock().unwrap_or_else(|e| e.into_inner()) = None;
            tally("entered", "stop");
            let _ = imp.stop();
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
            imp,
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
        // 1. Fail outbound calls immediately so crate workers wake.
        *LEZ_DISPATCH.lock().unwrap_or_else(|e| e.into_inner()) = None;
        fail_outstanding();
        // 2. Stop the crate.
        tally("entered", "stop");
        let _ = self.imp.stop();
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
        // Zeroed when the job is dropped before it runs; the crate zeroes what it is given.
        let password = Sensitive::new(request.expose().password.as_str().to_owned());
        drop(request);
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "unlock_keystore",
            Box::new(move |imp| tstr_reply(imp.unlock_keystore(password.into_inner()))),
        );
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
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "lock_keystore",
            Box::new(|imp| tstr_reply(imp.lock_keystore())),
        );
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
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "unlock_keystore_auto",
            Box::new(|imp| tstr_reply(imp.unlock_keystore_auto())),
        );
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
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "remember_keystore_password",
            Box::new(|imp| tstr_reply(imp.remember_keystore_password())),
        );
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
        let reg = request.registry_id.0.into_string();
        let id = request.rln_identifier_hex.0.into_string();
        let opts = request.options_json.into_string();
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "register_membership",
            Box::new(move |imp| tstr_reply(imp.register_membership(reg, id, opts))),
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
        let reg = request.registry_id.0.into_string();
        let id = request.rln_identifier_hex.0.into_string();
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_membership_state",
            Box::new(move |imp| tstr_reply(imp.get_membership_state(reg, id))),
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
        let reg = request.registry_id.0.into_string();
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_memberships",
            Box::new(move |imp| tstr_reply(imp.get_memberships(reg))),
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
        let reg = request.registry_id.0.into_string();
        let id = request.rln_identifier_hex.0.into_string();
        let sel = request.selector_json.into_string();
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "select_membership",
            Box::new(move |imp| tstr_reply(imp.select_membership(reg, id, sel))),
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
        let reg = request.registry_id.0.into_string();
        let leaf = request.leaf_index;
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_merkle_proof",
            Box::new(move |imp| tstr_reply(imp.get_merkle_proof(reg, leaf))),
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
        let reg = request.registry_id.0.into_string();
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_valid_roots",
            Box::new(move |imp| tstr_reply(imp.get_valid_roots(reg))),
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
        let reg = request.registry_id.0.into_string();
        let id = request.rln_identifier_hex.0.into_string();
        let sig = request.signal_hex.into_string();
        let ts = request.timestamp.0.into_string();
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "generate_proof",
            Box::new(move |imp| result_reply(imp.generate_proof(reg, id, sig, ts))),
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
        let reg = request.registry_id.0.into_string();
        let id = request.rln_identifier_hex.0.into_string();
        let sig = request.signal_hex.into_string();
        let ts = request.timestamp.0.into_string();
        let proof = request.proof_json.into_string();
        let fut = self.invoke_lane(
            &self.fast_lane,
            inv,
            "validate_proof",
            Box::new(move |imp| result_reply(imp.validate_proof(reg, id, sig, ts, proof))),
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
        let reg = request.registry_id.0.into_string();
        let id = request.rln_identifier_hex.0.into_string();
        let ts = request.timestamp.0.into_string();
        let fut = self.invoke_lane(
            &self.fast_lane,
            inv,
            "get_epoch_quota",
            Box::new(move |imp| result_reply(imp.get_epoch_quota(reg, id, ts))),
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
        let reg = request.registry_id.0.into_string();
        let id = request.rln_identifier_hex.0.into_string();
        let fut = self.invoke_lane(
            &self.general_lane,
            inv,
            "get_registry_parameters",
            Box::new(move |imp| result_reply(imp.get_registry_parameters(reg, id))),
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

#[cfg(test)]
mod reply_tests;

#[cfg(test)]
#[allow(unsafe_code)] // the allocator below
mod tests {
    use super::*;
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::AtomicUsize;

    /// What the tests mark. No other test of the crate writes it.
    const NEEDLE: &[u8] = b"marked-payload-5f0c2a";

    /// Counts freed blocks that still hold `NEEDLE`. `realloc` is the trait's own, so a buffer
    /// that grows frees its old block through here too.
    struct FreedScan;

    static FREED_WITH_NEEDLE: AtomicUsize = AtomicUsize::new(0);

    // SAFETY: every call goes to `System`, and a block is only read before it is freed.
    unsafe impl GlobalAlloc for FreedScan {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            // Zeroed, so the scan below never reads uninitialized memory.
            unsafe { System.alloc_zeroed(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            let mut matched = 0;
            for i in 0..layout.size() {
                let b = unsafe { std::ptr::read_volatile(ptr.add(i)) };
                matched = if b == NEEDLE[matched] {
                    matched + 1
                } else {
                    usize::from(b == NEEDLE[0])
                };
                if matched == NEEDLE.len() {
                    FREED_WITH_NEEDLE.fetch_add(1, Ordering::SeqCst);
                    break;
                }
            }
            unsafe { System.dealloc(ptr, layout) };
        }
    }

    #[global_allocator]
    static ALLOC: FreedScan = FreedScan;

    fn needle() -> String {
        String::from_utf8(NEEDLE.to_vec()).unwrap()
    }

    fn auto_unlock_reply() -> serde_json::Value {
        let mut v = serde_json::json!({ "membership_count": 0, "unlocked": true });
        v["secret"] = serde_json::Value::String(needle()); // moved, as the crate does
        v
    }

    /// Runs `f` and returns how many freed blocks held the needle. One test uses it, since the
    /// count is the process's.
    fn freed_by(f: impl FnOnce()) -> usize {
        let before = FREED_WITH_NEEDLE.load(Ordering::SeqCst);
        f();
        FREED_WITH_NEEDLE.load(Ordering::SeqCst) - before
    }

    #[test]
    fn no_copy_of_a_marked_payload_is_freed_unzeroed() {
        // The scan sees an unwiped copy, also one a growing buffer leaves behind.
        assert!(freed_by(|| drop(needle())) > 0);
        assert!(freed_by(|| drop(auto_unlock_reply().to_string())) > 0);

        // The reply's whole way: the crate's value, its text, the parsed copy, the answer.
        let n = freed_by(|| {
            let reply = Reply(tstr_reply(marked_reply(Ok(auto_unlock_reply()))));
            let answer = answer_of("unlock_keystore_auto", Some(reply)).ok().expect("an answer");
            assert!(answer.expose().contains("\"secret\""));
            drop(answer);
        });
        assert_eq!(n, 0);

        // A reply nobody reads, one the crate malformed, and one over its bound.
        assert_eq!(freed_by(|| drop(Reply(auto_unlock_reply()))), 0);
        let n = freed_by(|| {
            let text = Sensitive::new(format_needle("[\"", "\"]"));
            assert!(tstr_answer(text, 4096).is_err());
            let text = Sensitive::new(format_needle("{\"secret\":\"", "\"}"));
            assert!(tstr_answer(text, 8).is_err());
        });
        assert_eq!(n, 0);
    }

    /// `head` + needle + `tail` in one allocation.
    fn format_needle(head: &str, tail: &str) -> String {
        let mut s = String::with_capacity(256);
        s.push_str(head);
        NEEDLE.iter().for_each(|b| s.push(*b as char));
        s.push_str(tail);
        s
    }

    #[test]
    fn a_marked_reply_reads_as_the_plain_one() {
        let value = serde_json::json!({ "membership_count": 2, "source": "created", "secret": "ab\"c" });
        assert_eq!(marked_reply(Ok(value.clone())), crate::reply(Ok(value)));
        let failed = || Err(crate::ApiError::internal("no"));
        assert_eq!(marked_reply(failed()), crate::reply(failed()));
    }
}

#[cfg(test)]
mod panic_tests {
    /// What the planted panic says. It must not reach standard error.
    const TOKEN: &str = "planted-5c2e91";
    const PROBE: &str = "LCN_MODULE_PANIC_PROBE";

    /// The panic is on a thread the SDK does not know, as the library's own are. Each probe runs in
    /// a child process, without output capture, and its standard error is read.
    fn stderr_of(probe: &str) -> String {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "logos_module::panic_tests::a_panic_prints_no_message"])
            .args(["--nocapture", "--test-threads=1"])
            .env(PROBE, probe)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(out.status.success(), "{stderr}");
        stderr
    }

    #[test]
    fn a_panic_prints_no_message() {
        match std::env::var(PROBE).as_deref() {
            Ok(probe) => {
                if probe == "init's call" {
                    super::quiet_panics();
                }
                assert!(std::thread::spawn(|| panic!("{TOKEN}")).join().is_err());
            }
            Err(_) => {
                let quiet = stderr_of("init's call");
                assert!(quiet.contains("(message not printed)"), "{quiet}");
                assert!(!quiet.contains(TOKEN), "{quiet}");
                // The control: without the call the message is printed, so the test would see it.
                assert!(stderr_of("no call").contains(TOKEN));
            }
        }
    }
}
