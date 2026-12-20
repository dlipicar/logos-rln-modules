// lez_rln_module's native Logos Core Rust SDK integration (stepSDK-plan §7.3 Offer 1).
//
// Exports `logos_lez_rln_module_MODULE_*` and `logos_lez_rln_module_CALL_*` (including
// `_MODULE_async_api`) directly from this `cdylib` crate via `::logos_sdk`, with zero
// stand-in `logos-rust-sdk` crate, zero LIDL trait, and zero Nim kit.

#[allow(unsafe_code, warnings)]
#[path = "generated/lez_rln_module_types.rs"]
mod lez_rln_module_types;
#[allow(unsafe_code, warnings)]
#[path = "generated/lez_rln_module_provider.rs"]
mod lez_rln_module_provider;
#[allow(unsafe_code, warnings)]
#[path = "generated/lez_rln_module_module.rs"]
mod lez_rln_module_module;

/// Bridges exported C ABI symbols (including `_MODULE_async_api`) to `logos-sdk`'s confined runtime.
type Hooks = ::logos_sdk::async_provider::ConfinedHooks<
    lez_rln_module_provider::ConfinedRuntime<LezRlnAdapter>,
>;

use ::logos_sdk as sdk;
use lez_rln_module_provider::ConfinedProvider;
use lez_rln_module_types::configuration::lez_rln::{ConfigLogLevel, Configuration};
use lez_rln_module_types::lez_rln as t;
use sdk::async_provider::{ConfinedModuleInit, ConfinedServices, Invocation};
use sdk::executor::spawn_local;
use sdk::failure::{ErrorCode, Failure};
use sdk::lanes::{DestroyPolicy, FullQueuePolicy, LaneConfig, LanePool, LaneSubmitError};
use sdk::typed::BoundedText;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::future::Future;
use std::io::Write;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const FAST_WORKERS: usize = 2;
const GENERAL_WORKERS: usize = 4;
const LANE_QUEUE_BOUND: usize = 64;
const READY_TIMEOUT_MS: u64 = 10_000;
const SHUTDOWN_WAIT_MS: u64 = 200;

static STARTED: AtomicBool = AtomicBool::new(false);

// -- call census (DECISIONS G656) -------------------------------------------------------------

static CENSUS: Mutex<BTreeMap<String, BTreeMap<String, u64>>> = Mutex::new(BTreeMap::new());

fn tally(point: &str, key: &str) {
    let mut c = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
    *c.entry(point.to_string()).or_default().entry(key.to_string()).or_insert(0) += 1;
}

fn census_json() -> String {
    let c = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
    serde_json::to_string(&*c).unwrap_or_else(|_| "{}".into())
}

// -- logging & configuration / wallet home (L11, L15, G542) -----------------------------------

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

    fn from_config(lvl: &ConfigLogLevel) -> Self {
        match lvl {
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
}

fn log_msg(current: LogLevel, level: LogLevel, msg: &str) {
    if level < current || current == LogLevel::None {
        return;
    }
    let line = format!("lez_rln_module {}: {msg}\n", level.as_str());
    let _ = std::io::stderr().write_all(line.as_bytes());
}

struct Settings {
    sequencer_url: Option<String>,
    network: Option<String>,
    log_level: LogLevel,
}

const CRATE_ENV: [&str; 5] = [
    "LEE_WALLET_HOME_DIR",
    "LEZ_RLN_SEQUENCER",
    "LEZ_RLN_NETWORK",
    "LEZ_RLN_PAYER",
    "LEZ_RLN_PAYER_KEY",
];

fn valid_url(url: &str) -> bool {
    let rest = if let Some(r) = url.strip_prefix("http://") {
        r
    } else if let Some(r) = url.strip_prefix("https://") {
        r
    } else {
        return false;
    };
    if rest.is_empty() {
        return false;
    }
    url.bytes().all(|b| b > b' ' && b <= b'~' && b != b'"' && b != b'\\')
}

fn valid_network(n: &str) -> bool {
    (1..=64).contains(&n.len())
        && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn settings_of(config: &Configuration) -> Result<Settings, String> {
    let sequencer_url = match &config.sequencer_url {
        Some(u) => {
            let s = u.as_str();
            if !valid_url(s) {
                return Err("sequencer_url must be an http:// or https:// URL".into());
            }
            Some(s.to_owned())
        }
        None => None,
    };
    let network = match &config.network {
        Some(n) => {
            if sequencer_url.is_none() {
                return Err("network names the network of sequencer_url, and needs it".into());
            }
            let s = n.as_str();
            if !valid_network(s) {
                return Err("network must be a lowercase CAIP-2 reference".into());
            }
            Some(s.to_owned())
        }
        None => None,
    };
    let log_level = config
        .log
        .as_ref()
        .and_then(|l| l.level.as_ref())
        .map(LogLevel::from_config)
        .unwrap_or(LogLevel::Warn);
    Ok(Settings { sequencer_url, network, log_level })
}

fn crate_env_set() -> Option<&'static str> {
    for name in CRATE_ENV {
        if let Ok(v) = std::env::var(name) {
            if !v.trim().is_empty() {
                return Some(name);
            }
        }
    }
    None
}

fn wallet_config_json(sequencer: &str) -> String {
    serde_json::json!({
        "gas_limit": 10_000_000u64,
        "multi_sequencer_client_config": { "calibration_limit": 3, "distribution_limit": 1 },
        "seq_block_poll_max_amount": 100,
        "seq_poll_max_retries": 10,
        "seq_poll_timeout": "30s",
        "seq_tx_poll_max_blocks": 15,
        "sequencer": { "sequencer_addr": sequencer },
        "sequencer_addr": sequencer,
        "sequencers": [{ "sequencer_addr": sequencer }],
    })
    .to_string()
}

fn sequencer_of(doc: &serde_json::Value) -> String {
    let candidates = [
        doc.get("sequencer").and_then(|s| s.get("sequencer_addr")),
        doc.get("sequencers").and_then(|a| a.get(0)).and_then(|s| s.get("sequencer_addr")),
        doc.get("sequencer_addr"),
    ];
    for c in candidates {
        if let Some(s) = c.and_then(|v| v.as_str()) {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return trimmed.to_owned();
            }
        }
    }
    String::new()
}

fn write_new_0600(path: &Path, contents: &str) -> Result<(), String> {
    let tmp = PathBuf::from(format!("{}.lcn-tmp", path.display()));
    let _ = fs::remove_file(&tmp);
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)
        .map_err(|e| format!("create {}: {e}", tmp.display()))?;
    f.write_all(contents.as_bytes()).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    f.sync_all().map_err(|e| format!("fsync {}: {e}", tmp.display()))?;
    drop(f);
    fs::rename(&tmp, path).map_err(|e| format!("rename {}: {e}", tmp.display()))?;
    Ok(())
}

fn tighten(path: &Path, dir: bool) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(|e| format!("stat {}: {e}", path.display()))?;
    if meta.file_type().is_symlink() {
        return Ok(());
    }
    let mode = meta.mode() & 0o777;
    let want = if dir { 0o700 } else { 0o600 };
    if (mode & 0o077) != 0 || (dir && (mode & 0o700) != 0o700) {
        fs::set_permissions(path, fs::Permissions::from_mode(want))
            .map_err(|e| format!("chmod {}: {e}", path.display()))?;
    }
    Ok(())
}

fn tighten_tree(dir: &Path) -> Result<(), String> {
    tighten(dir, true)?;
    for entry in fs::read_dir(dir).map_err(|e| format!("list {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| format!("list {}: {e}", dir.display()))?;
        let path = entry.path();
        let ft = entry.file_type().map_err(|e| format!("type {}: {e}", path.display()))?;
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            tighten_tree(&path)?;
        } else if ft.is_file() {
            tighten(&path, false)?;
        }
    }
    Ok(())
}

#[allow(unsafe_code)]
fn set_private_umask() {
    extern "C" {
        fn umask(mask: u32) -> u32;
    }
    unsafe {
        umask(0o077);
    }
}

fn prepare_home(state_dir: &str, s: &Settings) -> Result<String, String> {
    set_private_umask();
    let home = Path::new(state_dir).join("wallet-home");
    if !home.exists() {
        fs::create_dir(&home).map_err(|e| format!("create {}: {e}", home.display()))?;
        fs::set_permissions(&home, fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("chmod {}: {e}", home.display()))?;
    }
    tighten_tree(&home)?;
    if let Some(url) = &s.sequencer_url {
        let cfg = home.join("wallet_config.json");
        if cfg.exists() {
            let raw = fs::read_to_string(&cfg).map_err(|e| format!("{}: {e}", cfg.display()))?;
            let doc: serde_json::Value =
                serde_json::from_str(&raw).map_err(|e| format!("{}: {e}", cfg.display()))?;
            let had = sequencer_of(&doc);
            if had != *url {
                return Err(format!(
                    "the wallet home is bound to the sequencer {had}, not {url}: a home is never re-pointed"
                ));
            }
        } else {
            write_new_0600(&cfg, &wallet_config_json(url))?;
        }
        if let Some(n) = &s.network {
            let marker = home.join("network.json");
            if marker.exists() {
                let raw =
                    fs::read_to_string(&marker).map_err(|e| format!("{}: {e}", marker.display()))?;
                let doc: serde_json::Value =
                    serde_json::from_str(&raw).map_err(|e| format!("{}: {e}", marker.display()))?;
                let had = doc.get("network").and_then(|v| v.as_str()).unwrap_or("");
                if had != n {
                    return Err(format!("the wallet home is bound to the network {had}, not {n}"));
                }
            } else {
                let body = serde_json::json!({ "network": n, "source": "env" }).to_string();
                write_new_0600(&marker, &body)?;
            }
        }
    }
    Ok(home.to_string_lossy().into_owned())
}

// -- reply parsing & bounds (G540, G541, G653) ------------------------------------------------

#[derive(Clone, Debug)]
struct Refusal {
    code: t::FailureCode,
    detail: Option<String>,
}

type Answer = Result<String, Refusal>;

const MAX_DETAIL: usize = 256;

fn clip(s: &str, limit: usize) -> String {
    if s.len() <= limit {
        return s.to_owned();
    }
    let mut n = limit.saturating_sub(3);
    while n > 0 && !s.is_char_boundary(n) {
        n -= 1;
    }
    format!("{}...", &s[..n])
}

fn refusal(code: t::FailureCode, detail: impl Into<Option<String>>) -> Refusal {
    let detail = detail.into().and_then(|d| {
        if d.is_empty() {
            None
        } else {
            Some(clip(&d, MAX_DETAIL))
        }
    });
    Refusal { code, detail }
}

fn bound_of(meth: &str) -> usize {
    match meth {
        "get_valid_roots" => 65_536,
        "get_merkle_proofs" => 4_194_304,
        "register_member" | "get_fee_state" => 16_384,
        "get_native_balance" | "get_membership" | "get_registry_bounds" => 4_096,
        "wallet_status" | "use_network" | "check_registry" => 8_192,
        _ => 0,
    }
}

fn refusal_of(doc: &serde_json::Value) -> Option<Refusal> {
    let obj = doc.as_object()?;
    if obj.len() != 1 {
        return None;
    }
    let text = obj.get("error")?.as_str()?;
    let (kind, reason) = match text.find(':') {
        Some(i) => (text[..i].trim(), text[i + 1..].trim()),
        None => (text.trim(), ""),
    };
    let code = match kind {
        "invalid_commitment" => Some(t::FailureCode::InvalidCommitment),
        "invalid_rate_limit" => Some(t::FailureCode::InvalidRateLimit),
        "registry_full" => Some(t::FailureCode::RegistryFull),
        "tree_full" => Some(t::FailureCode::TreeFull),
        "insufficient_balance" => Some(t::FailureCode::InsufficientBalance),
        _ => None,
    };
    match code {
        Some(c) => Some(refusal(c, Some(reason.to_owned()))),
        None => Some(refusal(t::FailureCode::Failed, Some(text.to_owned()))),
    }
}

fn send_failure_of(doc: &serde_json::Value) -> Option<Refusal> {
    if !doc.get("pending").and_then(|v| v.as_bool()).unwrap_or(false) {
        return None;
    }
    let carried = doc.get("tx_result")?;
    let parsed_str;
    let r = if let Some(s) = carried.as_str() {
        parsed_str = serde_json::from_str::<serde_json::Value>(s).ok()?;
        &parsed_str
    } else if carried.is_object() {
        carried
    } else {
        return None;
    };
    let obj = r.as_object()?;
    if obj.get("success").and_then(|v| v.as_bool()) != Some(false) {
        return None;
    }
    let why = obj.get("error").and_then(|v| v.as_str()).map(str::trim).unwrap_or("");
    let hash = obj.get("tx_hash").and_then(|v| v.as_str()).map(str::trim).unwrap_or("");
    let mut detail = format!(
        "the wallet's send failed ({}",
        if why.is_empty() { "no error given" } else { why }
    );
    if !hash.is_empty() {
        detail.push_str(&format!(", tx {hash}"));
    }
    detail.push_str("); it may still land, so confirm with get_membership");
    Some(refusal(t::FailureCode::Failed, Some(detail)))
}

fn answer_of(meth: &str, raw: Option<serde_json::Value>) -> Answer {
    let Some(outer) = raw else {
        return Err(refusal(t::FailureCode::Failed, Some(format!("the crate has no method {meth}"))));
    };
    let text = match outer {
        serde_json::Value::String(s) => s,
        serde_json::Value::Object(map) => {
            let msg = map
                .get("message")
                .and_then(|m| m.as_str())
                .unwrap_or("the call was refused")
                .to_owned();
            return Err(refusal(t::FailureCode::Failed, Some(msg)));
        }
        _ => return Err(refusal(t::FailureCode::Failed, Some("an unreadable reply".into()))),
    };
    if text.is_empty() {
        return Err(refusal(t::FailureCode::Failed, None));
    }
    let bound = bound_of(meth);
    if bound == 0 || text.len() > bound {
        return Err(refusal(t::FailureCode::TooLarge, Some(format!("{} bytes", text.len()))));
    }
    let doc: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => {
            return Err(refusal(
                t::FailureCode::Failed,
                Some("the crate's reply is not one JSON document".into()),
            ))
        }
    };
    if !doc.is_object() && !doc.is_array() {
        return Err(refusal(
            t::FailureCode::Failed,
            Some("the crate's reply is not a JSON object or array".into()),
        ));
    }
    if meth == "register_member" && doc.is_object() {
        if let Some(r) = refusal_of(&doc) {
            return Err(r);
        }
        if let Some(f) = send_failure_of(&doc) {
            return Err(f);
        }
    }
    Ok(text)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sent {
    Nothing,
    Registration,
    Unknown,
}

fn sent_of(raw: &Option<serde_json::Value>) -> Sent {
    let Some(outer) = raw else { return Sent::Nothing };
    let text = match outer {
        serde_json::Value::Object(_) => return Sent::Nothing,
        serde_json::Value::String(s) => s,
        _ => return Sent::Unknown,
    };
    if text.is_empty() {
        return Sent::Nothing;
    }
    let Ok(doc) = serde_json::from_str::<serde_json::Value>(text) else {
        return Sent::Unknown;
    };
    if !doc.is_object() {
        return Sent::Unknown;
    }
    if refusal_of(&doc).is_some() || doc.get("already_registered").is_some() {
        return Sent::Nothing;
    }
    if doc.get("pending").and_then(|v| v.as_bool()) == Some(true) {
        return Sent::Registration;
    }
    Sent::Unknown
}

fn to_lez_failure(r: Refusal) -> t::Failure {
    let detail = r.detail.and_then(|d| BoundedText::<1, 256>::new(d).ok());
    t::Failure { code: r.code, detail }
}

// -- async helpers (oneshot + timer) ----------------------------------------------------------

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

// Lightweight Condvar-driven timer for the one-payer queue (no external deps; joins cleanly on stop).
struct TimerState {
    stopped: bool,
    entries: Vec<(Instant, Waker)>,
}

struct TimerHub {
    shared: Arc<(Mutex<TimerState>, Condvar)>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl TimerHub {
    fn new() -> Arc<Self> {
        let shared = Arc::new((
            Mutex::new(TimerState { stopped: false, entries: Vec::new() }),
            Condvar::new(),
        ));
        let s = Arc::clone(&shared);
        let h = std::thread::Builder::new()
            .name("lcn-lez-timer".into())
            .spawn(move || {
                let (lock, cv) = &*s;
                let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
                loop {
                    if g.stopped {
                        for (_, w) in g.entries.drain(..) {
                            w.wake();
                        }
                        break;
                    }
                    let now = Instant::now();
                    let mut ready = Vec::new();
                    let mut next: Option<Instant> = None;
                    let mut i = 0;
                    while i < g.entries.len() {
                        if g.entries[i].0 <= now {
                            ready.push(g.entries.swap_remove(i).1);
                        } else {
                            let d = g.entries[i].0;
                            next = Some(match next {
                                Some(cur) => cur.min(d),
                                None => d,
                            });
                            i += 1;
                        }
                    }
                    if !ready.is_empty() {
                        // A waker runs without the lock, and a deadline set meanwhile is not in
                        // `next`: look again before waiting.
                        drop(g);
                        for w in ready {
                            w.wake();
                        }
                        g = lock.lock().unwrap_or_else(|e| e.into_inner());
                        continue;
                    }
                    match next {
                        Some(d) => {
                            let wait = d.saturating_duration_since(Instant::now());
                            if !wait.is_zero() {
                                g = cv.wait_timeout(g, wait).unwrap_or_else(|e| e.into_inner()).0;
                            }
                        }
                        None => {
                            g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
                        }
                    }
                }
            })
            .expect("spawn lez timer thread");
        Arc::new(TimerHub { shared, thread: Mutex::new(Some(h)) })
    }

    fn stop(&self) {
        let (lock, cv) = &*self.shared;
        {
            let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
            g.stopped = true;
            cv.notify_all();
        }
        if let Some(h) = self.thread.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = h.join();
        }
    }

    fn register(&self, deadline: Instant, waker: Waker) {
        let (lock, cv) = &*self.shared;
        let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
        if g.stopped {
            drop(g);
            waker.wake();
            return;
        }
        g.entries.push((deadline, waker));
        cv.notify_one();
    }
}

// -- one-payer registration queue (DECISIONS G652-G655) ---------------------------------------

/// The queue's bounds (G652).
#[derive(Clone, Copy)]
struct Timing {
    /// How long a call waits for its turn.
    wait_bound: Duration,
    /// How long a send holds the payer at most.
    hold_bound: Duration,
    /// How often a held payer's registration is read.
    poll_every: Duration,
    /// How many registrations may wait.
    max_waiters: usize,
}

const TIMING: Timing = Timing {
    wait_bound: Duration::from_secs(150),
    hold_bound: Duration::from_secs(300),
    poll_every: Duration::from_secs(2),
    max_waiters: 4,
};

/// The crate calls the queue makes on the general lane. The tests give their own.
#[derive(Clone)]
struct QueueCalls {
    register_member: Arc<dyn Fn(RegisterCall) -> String + Send + Sync>,
    /// `get_membership(config, commitment)`.
    get_membership: Arc<dyn Fn(String, String) -> String + Send + Sync>,
}

impl QueueCalls {
    fn to_the_crate() -> Self {
        QueueCalls {
            register_member: Arc::new(|c: RegisterCall| {
                crate::LogosLezRlnModuleImpl.register_member(
                    c.config,
                    c.payer,
                    c.commitment,
                    c.rate_limit,
                )
            }),
            get_membership: Arc::new(|config, commitment| {
                crate::LogosLezRlnModuleImpl.get_membership(config, commitment)
            }),
        }
    }
}

#[derive(Clone)]
struct RegisterCall {
    config: String,
    payer: String,
    commitment: String,
    rate_limit: i64,
}

#[derive(Clone)]
struct SendOutcome {
    answer: Answer,
    sent: Sent,
    reply: String,
    cancelled: bool,
}

fn stopping_outcome() -> SendOutcome {
    SendOutcome {
        answer: Err(refusal(t::FailureCode::Stopping, None)),
        sent: Sent::Nothing,
        reply: String::new(),
        cancelled: false,
    }
}

/// A registration whose send was out when the queue stopped (G655). Its reply is dropped, so the
/// module has no outcome to answer, and it may have been sent.
fn cancelled_outcome() -> SendOutcome {
    SendOutcome { sent: Sent::Unknown, cancelled: true, ..stopping_outcome() }
}

fn base58_account(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    const ALPHABET: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let mut bytes = vec![0u8];
    for b in text.bytes() {
        let Some(val) = ALPHABET.iter().position(|&c| c == b) else {
            return String::new();
        };
        let mut carry = val as u32;
        for byte in &mut bytes {
            carry += (*byte as u32) * 58;
            *byte = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xff) as u8);
            carry >>= 8;
        }
    }
    for b in text.bytes() {
        if b != b'1' {
            break;
        }
        bytes.push(0);
    }
    while bytes.len() > 1 && *bytes.last().unwrap() == 0 && bytes.len() > 32 {
        bytes.pop();
    }
    if bytes.len() > 32 {
        return String::new();
    }
    let mut full = vec![0u8; 32 - bytes.len()];
    for &b in bytes.iter().rev() {
        full.push(b);
    }
    let mut out = String::with_capacity(64);
    for b in full {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn strip_hex(text: &str) -> &str {
    let t = text.trim();
    t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t)
}

fn account_key(text: &str) -> String {
    let h = strip_hex(text);
    if h.len() == 64 {
        return h.to_ascii_lowercase();
    }
    base58_account(text.trim())
}

fn commitment_key(text: &str) -> String {
    strip_hex(text).to_ascii_lowercase()
}

struct Waiter {
    identity: String,
    call: RegisterCall,
    callers: usize,
    dispatched: bool,
    started: bool,
    done: bool,
    outcome: Option<SendOutcome>,
    started_wakers: Vec<Waker>,
    done_wakers: Vec<Waker>,
}

impl Waiter {
    fn new(identity: String, call: RegisterCall) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Waiter {
            identity,
            call,
            callers: 1,
            dispatched: false,
            started: false,
            done: false,
            outcome: None,
            started_wakers: Vec::new(),
            done_wakers: Vec::new(),
        }))
    }

    fn mark_started(&mut self) {
        self.started = true;
        for w in self.started_wakers.drain(..) {
            w.wake();
        }
    }

    fn finish(&mut self, o: SendOutcome) {
        if self.done {
            return;
        }
        self.outcome = Some(o);
        self.started = true;
        self.done = true;
        for w in self.started_wakers.drain(..) {
            w.wake();
        }
        for w in self.done_wakers.drain(..) {
            w.wake();
        }
    }
}

struct PayerState {
    stopping: bool,
    holder: String,
    hold_call: Option<RegisterCall>,
    last_sent: String,
    held_until: Instant,
    next_poll: Instant,
    sending: Option<Rc<RefCell<Waiter>>>,
    waiters: Vec<Rc<RefCell<Waiter>>>,
    runner_active: bool,
    runner_waker: Option<Waker>,
    runner_notified: bool,
}

struct PayerQueue {
    state: RefCell<PayerState>,
    timer: Arc<TimerHub>,
    general_lane: Arc<LanePool>,
    destroying: Rc<Cell<bool>>,
    timing: Timing,
    calls: QueueCalls,
}

impl PayerQueue {
    fn new(general_lane: Arc<LanePool>, destroying: Rc<Cell<bool>>) -> Rc<Self> {
        Self::with(general_lane, destroying, TIMING, QueueCalls::to_the_crate())
    }

    fn with(
        general_lane: Arc<LanePool>,
        destroying: Rc<Cell<bool>>,
        timing: Timing,
        calls: QueueCalls,
    ) -> Rc<Self> {
        let now = Instant::now();
        Rc::new(PayerQueue {
            state: RefCell::new(PayerState {
                stopping: false,
                holder: String::new(),
                hold_call: None,
                last_sent: String::new(),
                held_until: now,
                next_poll: now,
                sending: None,
                waiters: Vec::new(),
                runner_active: false,
                runner_waker: None,
                runner_notified: false,
            }),
            timer: TimerHub::new(),
            general_lane,
            destroying,
            timing,
            calls,
        })
    }

    fn wake_runner(st: &mut PayerState) {
        st.runner_notified = true;
        if let Some(w) = st.runner_waker.take() {
            w.wake();
        }
    }

    fn ensure_runner(self: &Rc<Self>) {
        let need_spawn = {
            let mut st = self.state.borrow_mut();
            if st.runner_active {
                Self::wake_runner(&mut st);
                false
            } else {
                st.runner_active = true;
                true
            }
        };
        if need_spawn {
            let q = Rc::clone(self);
            spawn_local(async move {
                q.run_loop().await;
            });
        }
    }

    fn leave(&self, w: &Rc<RefCell<Waiter>>) {
        let should_remove = {
            let mut wb = w.borrow_mut();
            wb.callers = wb.callers.saturating_sub(1);
            wb.callers == 0 && !wb.dispatched
        };
        if should_remove {
            let mut st = self.state.borrow_mut();
            if let Some(pos) = st.waiters.iter().position(|x| Rc::ptr_eq(x, w)) {
                st.waiters.remove(pos);
                tally("waiter", "gone");
            }
            Self::wake_runner(&mut st);
        }
    }

    fn stop(&self) {
        let mut st = self.state.borrow_mut();
        st.stopping = true;
        if let Some(s) = st.sending.as_ref() {
            s.borrow_mut().finish(cancelled_outcome());
        }
        for w in &st.waiters {
            let mut wb = w.borrow_mut();
            if !wb.done {
                tally("waiter", "stopped");
            }
            wb.finish(stopping_outcome());
        }
        st.waiters.clear();
        Self::wake_runner(&mut st);
        drop(st);
        self.timer.stop();
    }

    async fn dispatch_on_lane(
        self: &Rc<Self>,
        meth: &'static str,
        work: Box<dyn FnOnce() -> String + Send + 'static>,
        origin: &'static str,
    ) -> Result<Option<serde_json::Value>, Refusal> {
        if self.destroying.get() || self.state.borrow().stopping {
            tally("refused", &format!("{meth}/{origin}/destroying"));
            return Err(refusal(t::FailureCode::Stopping, None));
        }
        let slot: Arc<OneshotSlot<Result<Option<serde_json::Value>, Failure>>> = OneshotSlot::new();
        let slot_run = Arc::clone(&slot);
        let slot_abort = Arc::clone(&slot);
        let job_id = self.general_lane.alloc_job_id();
        let res = self.general_lane.submit(
            job_id,
            meth,
            &|| false,
            None,
            Box::new(move || {
                tally("entered", meth);
                let out = Some(serde_json::Value::from(work()));
                slot_run.send(Ok(out));
            }),
            Box::new(move |f| {
                tally("dropped", meth);
                slot_abort.send(Err(f));
            }),
        );
        if let Err(e) = res {
            tally("refused", &format!("{meth}/{origin}/err"));
            let code = match e {
                LaneSubmitError::Closed => t::FailureCode::Stopping,
                _ => t::FailureCode::Failed,
            };
            return Err(refusal(code, Some(format!("the lane refused the call ({e:?})"))));
        }
        tally("dispatched", &format!("{meth}/{origin}"));

        // Wait until lane finishes OR queue stops.
        let q = Rc::clone(self);
        struct QueueLaneWait {
            slot: Arc<OneshotSlot<Result<Option<serde_json::Value>, Failure>>>,
            q: Rc<PayerQueue>,
        }
        impl Future for QueueLaneWait {
            type Output = Option<Result<Option<serde_json::Value>, Failure>>;
            fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
                if self.q.state.borrow().stopping {
                    return Poll::Ready(None);
                }
                let mut g = self.slot.state.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(v) = g.value.take() {
                    return Poll::Ready(Some(v));
                }
                g.waker = Some(cx.waker().clone());
                let mut st = self.q.state.borrow_mut();
                st.runner_waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
        match (QueueLaneWait { slot, q }).await {
            Some(Ok(raw)) => Ok(raw),
            Some(Err(_)) => Err(refusal(t::FailureCode::Stopping, None)),
            None => Err(refusal(t::FailureCode::Stopping, None)),
        }
    }

    async fn run_loop(self: Rc<Self>) {
        loop {
            if self.state.borrow().stopping {
                break;
            }
            // Drop gone waiters
            {
                let mut st = self.state.borrow_mut();
                let mut kept = Vec::with_capacity(st.waiters.len());
                for w in st.waiters.drain(..) {
                    if w.borrow().callers > 0 {
                        kept.push(w);
                    } else {
                        tally("waiter", "gone");
                    }
                }
                st.waiters = kept;
            }

            // Poll held payer if needed
            let poll_call = {
                let mut st = self.state.borrow_mut();
                if !st.holder.is_empty() && st.sending.is_none() {
                    let now = Instant::now();
                    if now >= st.held_until {
                        st.holder.clear();
                        st.hold_call = None;
                        st.last_sent.clear();
                        None
                    } else if now >= st.next_poll {
                        st.hold_call.clone()
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(call) = poll_call {
                let read = Arc::clone(&self.calls.get_membership);
                let landed = match self
                    .dispatch_on_lane(
                        "get_membership",
                        Box::new(move || read(call.config, call.commitment)),
                        "queue_read",
                    )
                    .await
                {
                    Ok(raw) => match answer_of("get_membership", raw) {
                        Ok(text) => serde_json::from_str::<serde_json::Value>(&text)
                            .ok()
                            .and_then(|d| d.get("registered").and_then(|v| v.as_bool()))
                            .unwrap_or(false),
                        Err(_) => false,
                    },
                    Err(_) => false,
                };
                let mut st = self.state.borrow_mut();
                if st.stopping {
                    break;
                }
                st.next_poll = Instant::now() + self.timing.poll_every;
                if landed {
                    st.holder.clear();
                    st.hold_call = None;
                    st.last_sent.clear();
                }
                continue;
            }

            // Pick next eligible waiter
            let next_waiter: Option<(Rc<RefCell<Waiter>>, bool)> = {
                let mut st = self.state.borrow_mut();
                let idx = if st.sending.is_some() {
                    None
                } else {
                    st.waiters.iter().position(|w| {
                        let wb = w.borrow();
                        wb.callers > 0 && (st.holder.is_empty() || wb.identity == st.holder)
                    })
                };
                if let Some(i) = idx {
                    let w = st.waiters.remove(i);
                    let shared = !st.holder.is_empty();
                    if !shared {
                        let wb = w.borrow();
                        st.holder = wb.identity.clone();
                        st.hold_call = Some(wb.call.clone());
                        st.held_until = Instant::now() + self.timing.hold_bound;
                    }
                    st.sending = Some(Rc::clone(&w));
                    {
                        let mut wb = w.borrow_mut();
                        wb.dispatched = true;
                        wb.mark_started();
                    }
                    tally("waiter", "send");
                    Some((w, shared))
                } else {
                    None
                }
            };

            if let Some((w, shared)) = next_waiter {
                let call = w.borrow().call.clone();
                let send = Arc::clone(&self.calls.register_member);
                let raw_res = self
                    .dispatch_on_lane("register_member", Box::new(move || send(call)), "queue_send")
                    .await;
                let mut st = self.state.borrow_mut();
                st.sending = None;
                if st.stopping {
                    w.borrow_mut().finish(cancelled_outcome());
                    break;
                }
                let outcome = match raw_res {
                    Ok(raw) => {
                        let reply = match &raw {
                            Some(v) => v.to_string(),
                            None => String::new(),
                        };
                        let sent = sent_of(&raw);
                        let answer = answer_of("register_member", raw);
                        SendOutcome { answer, sent, reply, cancelled: false }
                    }
                    Err(r) => SendOutcome {
                        answer: Err(r),
                        sent: Sent::Nothing,
                        reply: String::new(),
                        cancelled: false,
                    },
                };
                let again = shared && !outcome.reply.is_empty() && outcome.reply == st.last_sent;
                if outcome.sent == Sent::Nothing || again {
                    if !shared {
                        st.holder.clear();
                        st.hold_call = None;
                        st.last_sent.clear();
                    }
                } else {
                    st.held_until = Instant::now() + self.timing.hold_bound;
                    st.next_poll = Instant::now() + self.timing.poll_every;
                    st.last_sent = outcome.reply.clone();
                }
                w.borrow_mut().finish(outcome);
                continue;
            }

            // Sleep until next poll / hold expiry / wake
            let until = {
                let mut st = self.state.borrow_mut();
                if st.holder.is_empty() && st.waiters.is_empty() {
                    st.runner_active = false;
                    return;
                }
                st.runner_notified = false;
                if !st.holder.is_empty() {
                    st.held_until.min(st.next_poll)
                } else {
                    Instant::now() + self.timing.poll_every
                }
            };
            let q = Rc::clone(&self);
            struct RunnerSleep {
                q: Rc<PayerQueue>,
                until: Instant,
                registered: bool,
            }
            impl Future for RunnerSleep {
                type Output = ();
                fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
                    let this = self.get_mut();
                    let mut st = this.q.state.borrow_mut();
                    if st.stopping || st.runner_notified || Instant::now() >= this.until {
                        return Poll::Ready(());
                    }
                    st.runner_waker = Some(cx.waker().clone());
                    drop(st);
                    if !this.registered {
                        this.registered = true;
                        this.q.timer.register(this.until, cx.waker().clone());
                    }
                    Poll::Pending
                }
            }
            (RunnerSleep { q, until, registered: false }).await;
        }
        self.state.borrow_mut().runner_active = false;
    }

    async fn await_turn(
        self: Rc<Self>,
        w: Rc<RefCell<Waiter>>,
        inv: Invocation,
        arrived: Instant,
    ) -> Result<SendOutcome, Failure> {
        let deadline = arrived + self.timing.wait_bound;
        let mut cancelled_fut: Pin<Box<dyn Future<Output = ()> + 'static>> =
            Box::pin(inv.cancelled());
        let mut timer_registered = false;

        // Phase 1: wait for turn (bounded by WAIT_BOUND) or cancellation.
        struct WaitStarted<'a> {
            q: &'a Rc<PayerQueue>,
            w: &'a Rc<RefCell<Waiter>>,
            inv: &'a Invocation,
            cancelled_fut: &'a mut Pin<Box<dyn Future<Output = ()> + 'static>>,
            deadline: Instant,
            timer_registered: &'a mut bool,
        }
        enum StartRes {
            Started,
            TimedOut,
            Cancelled,
        }
        impl Future for WaitStarted<'_> {
            type Output = StartRes;
            fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<StartRes> {
                let this = self.get_mut();
                if this.inv.is_cancelled() || this.cancelled_fut.as_mut().poll(cx).is_ready() {
                    return Poll::Ready(StartRes::Cancelled);
                }
                let mut wb = this.w.borrow_mut();
                if wb.started || wb.done {
                    return Poll::Ready(StartRes::Started);
                }
                if Instant::now() >= this.deadline {
                    return Poll::Ready(StartRes::TimedOut);
                }
                wb.started_wakers.push(cx.waker().clone());
                drop(wb);
                if !*this.timer_registered {
                    *this.timer_registered = true;
                    this.q.timer.register(this.deadline, cx.waker().clone());
                }
                Poll::Pending
            }
        }

        match (WaitStarted {
            q: &self,
            w: &w,
            inv: &inv,
            cancelled_fut: &mut cancelled_fut,
            deadline,
            timer_registered: &mut timer_registered,
        })
        .await
        {
            StartRes::Cancelled => {
                let dispatched = w.borrow().dispatched;
                tally("caller", if dispatched { "cancelled_sending" } else { "cancelled_waiting" });
                self.leave(&w);
                if inv.is_teardown_cancelled() {
                    return Err(Failure::new(ErrorCode::NotReady, "the module was destroyed"));
                }
                return Err(Failure::new(ErrorCode::Cancelled, "register_member was cancelled"));
            }
            StartRes::TimedOut => {
                let (dispatched, done) = {
                    let wb = w.borrow();
                    (wb.dispatched, wb.done)
                };
                if !dispatched && !done {
                    self.leave(&w);
                    tally("caller", "bounded");
                    return Ok(SendOutcome {
                        answer: Err(refusal(
                            t::FailureCode::Failed,
                            Some(format!(
                                "an earlier registration from this payer is not confirmed after {} s; this one waited and nothing was sent",
                                self.timing.wait_bound.as_secs()
                            )),
                        )),
                        sent: Sent::Nothing,
                        reply: String::new(),
                        cancelled: false,
                    });
                }
            }
            StartRes::Started => {}
        }

        // Phase 2: wait for send outcome or cancellation.
        struct WaitDone<'a> {
            w: &'a Rc<RefCell<Waiter>>,
            inv: &'a Invocation,
            cancelled_fut: &'a mut Pin<Box<dyn Future<Output = ()> + 'static>>,
        }
        impl Future for WaitDone<'_> {
            type Output = Option<SendOutcome>;
            fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
                let this = self.get_mut();
                if this.inv.is_cancelled() || this.cancelled_fut.as_mut().poll(cx).is_ready() {
                    return Poll::Ready(None);
                }
                let mut wb = this.w.borrow_mut();
                if wb.done {
                    return Poll::Ready(Some(wb.outcome.clone().unwrap_or_else(stopping_outcome)));
                }
                wb.done_wakers.push(cx.waker().clone());
                Poll::Pending
            }
        }

        match (WaitDone { w: &w, inv: &inv, cancelled_fut: &mut cancelled_fut }).await {
            Some(outcome) => {
                {
                    let mut wb = w.borrow_mut();
                    wb.callers = wb.callers.saturating_sub(1);
                }
                tally("caller", "answered");
                Ok(outcome)
            }
            None => {
                let dispatched = w.borrow().dispatched;
                tally("caller", if dispatched { "cancelled_sending" } else { "cancelled_waiting" });
                self.leave(&w);
                if inv.is_teardown_cancelled() {
                    Err(Failure::new(ErrorCode::NotReady, "the module was destroyed"))
                } else {
                    Err(Failure::new(ErrorCode::Cancelled, "register_member was cancelled"))
                }
            }
        }
    }

    fn register(
        self: &Rc<Self>,
        call: RegisterCall,
        inv: Invocation,
    ) -> Pin<Box<dyn Future<Output = Result<SendOutcome, Failure>> + 'static>> {
        let arrived = Instant::now();
        let (waiter_or_imm, need_runner) = {
            let mut st = self.state.borrow_mut();
            if st.stopping {
                tally("queue", "stopping");
                (Err(stopping_outcome()), false)
            } else {
                let cfg_key = account_key(&call.config);
                let identity = format!(
                    "{}/{}",
                    if cfg_key.is_empty() { format!("text:{}", call.config) } else { cfg_key },
                    commitment_key(&call.commitment)
                );
                if let Some(s) = st.sending.as_ref().filter(|s| s.borrow().identity == identity) {
                    s.borrow_mut().callers += 1;
                    tally("queue", "joined_sending");
                    (Ok(Rc::clone(s)), false)
                } else if let Some(w) = st
                    .waiters
                    .iter()
                    .find(|w| {
                        let wb = w.borrow();
                        wb.identity == identity && wb.callers > 0
                    })
                    .cloned()
                {
                    w.borrow_mut().callers += 1;
                    tally("queue", "joined_waiting");
                    (Ok(w), false)
                } else if identity != st.holder && st.waiters.len() >= self.timing.max_waiters {
                    tally("queue", "full");
                    let n = st.waiters.len();
                    (
                        Err(SendOutcome {
                            answer: Err(refusal(
                                t::FailureCode::Failed,
                                Some(format!("{n} registrations already wait; nothing was sent")),
                            )),
                            sent: Sent::Nothing,
                            reply: String::new(),
                            cancelled: false,
                        }),
                        false,
                    )
                } else {
                    let w = Waiter::new(identity, call);
                    st.waiters.push(Rc::clone(&w));
                    tally("queue", "new");
                    (Ok(w), true)
                }
            }
        };
        if need_runner {
            self.ensure_runner();
        }
        let q = Rc::clone(self);
        match waiter_or_imm {
            Err(imm) => Box::pin(async move { Ok(imm) }),
            Ok(w) => Box::pin(async move { q.await_turn(w, inv, arrived).await }),
        }
    }
}

// -- ConfinedProvider adapter -----------------------------------------------------------------

pub struct LezRlnAdapter {
    _services: ConfinedServices,
    fast_lane: Arc<LanePool>,
    general_lane: Arc<LanePool>,
    log_level: LogLevel,
    destroying: Rc<Cell<bool>>,
    registrations: Rc<PayerQueue>,
}

impl LezRlnAdapter {
    fn invoke_lane(
        self: &Rc<Self>,
        meth: &'static str,
        work: Box<dyn FnOnce() -> String + Send + 'static>,
        fast: bool,
        inv: Invocation,
    ) -> Pin<Box<dyn Future<Output = Result<Answer, Failure>> + 'static>> {
        tally("arrived", meth);
        if self.destroying.get() {
            tally("refused", &format!("{meth}/handler/destroying"));
            return Box::pin(async move { Ok(Err(refusal(t::FailureCode::Stopping, None))) });
        }
        let pool = if fast { Arc::clone(&self.fast_lane) } else { Arc::clone(&self.general_lane) };
        let slot: Arc<OneshotSlot<Result<Answer, Failure>>> = OneshotSlot::new();
        let job_id = pool.alloc_job_id();

        let pool_cancel = Arc::clone(&pool);
        inv.set_cancel_hook(Box::new(move || {
            let _ = pool_cancel.cancel_queued(job_id);
        }));

        let slot_run = Arc::clone(&slot);
        let slot_abort = Arc::clone(&slot);
        let inv_run = inv.clone();
        let inv_check = inv.clone();
        let submit_res = pool.submit(
            job_id,
            meth,
            &move || inv_check.is_cancelled(),
            None,
            Box::new(move || {
                inv_run.clear_cancel_hook();
                tally("entered", meth);
                let raw = Some(serde_json::Value::from(work()));
                slot_run.send(Ok(answer_of(meth, raw)));
            }),
            Box::new(move |f| {
                tally("dropped", meth);
                slot_abort.send(Err(f));
            }),
        );
        match submit_res {
            Ok(()) => {
                tally("dispatched", &format!("{meth}/handler"));
                let cancelled_fut = Box::pin(inv.cancelled());
                let pool_drop = Arc::clone(&pool);
                Box::pin(LaneFuture {
                    slot,
                    inv,
                    cancelled_fut,
                    method: meth,
                    cancel_on_drop: Some(Box::new(move || {
                        let _ = pool_drop.cancel_queued(job_id);
                    })),
                })
            }
            Err(LaneSubmitError::Cancelled) => {
                tally("refused", &format!("{meth}/handler/cancelled"));
                Box::pin(async move {
                    Err(Failure::new(ErrorCode::Cancelled, format!("{meth} was cancelled")))
                })
            }
            Err(e) => {
                tally("refused", &format!("{meth}/handler/err"));
                let code = match e {
                    LaneSubmitError::Closed => t::FailureCode::Stopping,
                    _ => t::FailureCode::Failed,
                };
                Box::pin(async move {
                    Ok(Err(refusal(code, Some(format!("the lane refused the call ({e:?})")))))
                })
            }
        }
    }
}

macro_rules! map_resp {
    ($ans:expr, $resp:ident, $val_arm:ident, $fail_arm:ident, $min:expr, $max:expr) => {
        match $ans {
            Ok(v) => match BoundedText::<$min, $max>::new(v) {
                Ok(bt) => Ok(t::$resp::MapValue(t::$val_arm { value: bt })),
                Err(_) => Ok(t::$resp::MapFailure(t::$fail_arm {
                    failure: to_lez_failure(refusal(t::FailureCode::TooLarge, None)),
                })),
            },
            Err(r) => Ok(t::$resp::MapFailure(t::$fail_arm { failure: to_lez_failure(r) })),
        }
    };
}

/// Gives the SDK's panic hook the whole library (MODULE-KIT §6). The crate aborts on a panic
/// (Cargo.toml), so the hook is the only code that runs for one: from the first call on, no panic
/// of this library prints its message, on any thread.
fn quiet_panics() {
    sdk::panic::reinstall_panic_hook(sdk::panic::HookScope::WholeLibrary);
}

impl ConfinedProvider for LezRlnAdapter {
    fn init(init: ConfinedModuleInit, config: Configuration) -> Result<Self, Failure> {
        // Call 1 of 2: before the crate's start, which runs on the ready thread during the wait.
        quiet_panics();
        let Some(state_dir) = init.state_dir else {
            return Err(Failure::module("lez_rln_module needs a state directory"));
        };
        let settings = settings_of(&config).map_err(|e| {
            Failure::new(ErrorCode::InvalidParams, format!("lez_rln_module's configuration: {e}"))
        })?;
        if let Some(var) = crate_env_set() {
            return Err(Failure::module(format!(
                "lez_rln_module: the environment sets {var}, which would override the configured wallet; the Module Host's allow-list keeps it out (L11)"
            )));
        }
        let home = prepare_home(&state_dir, &settings)
            .map_err(|e| Failure::module(format!("lez_rln_module's wallet home: {e}")))?;

        if STARTED.swap(true, Ordering::SeqCst) {
            return Err(Failure::module(
                "lez_rln_module has already started in this process: one instance per process lifetime (G111)",
            ));
        }

        // Fast lane (wallet_status, use_network) never touches the chain -> DestroyPolicy::Join.
        // General lane (chain reads/writes inside the crate) cannot stop on
        // a silent sequencer -> DestroyPolicy::Detach (process placement).
        let fast_lane = init.services.add_lane(LaneConfig {
            name: "fast".into(),
            workers: FAST_WORKERS,
            queue_bound: LANE_QUEUE_BOUND,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Join,
        })?;
        let general_lane = init.services.add_lane(LaneConfig {
            name: "general".into(),
            workers: GENERAL_WORKERS,
            queue_bound: LANE_QUEUE_BOUND,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Detach,
        })?;

        let (tx, rx) = mpsc::channel::<()>();
        let ready_dir = state_dir;
        std::thread::Builder::new()
            .name("lcn-ready".into())
            .spawn(move || {
                crate::LogosLezRlnModuleImpl.on_context_ready(&ready_dir);
                let _ = tx.send(());
            })
            .map_err(|e| Failure::module(format!("lez_rln_module: failed to spawn ready thread: {e}")))?;
        let started = rx.recv_timeout(Duration::from_millis(READY_TIMEOUT_MS));
        // Call 2 of 2, the kit's place (MODULE-KIT §6): after the start, which could set a hook.
        quiet_panics();
        if started.is_err() {
            return Err(Failure::module(format!(
                "lez_rln_module: the crate's on_context_ready did not return within {READY_TIMEOUT_MS} ms"
            )));
        }

        let log_level = settings.log_level;
        log_msg(
            log_level,
            LogLevel::Info,
            &format!(
                "started; wallet home {home}, sequencer {}",
                settings.sequencer_url.as_deref().unwrap_or("(unset)")
            ),
        );

        let destroying = Rc::new(Cell::new(false));
        let registrations = PayerQueue::new(Arc::clone(&general_lane), Rc::clone(&destroying));
        Ok(LezRlnAdapter {
            _services: init.services,
            fast_lane,
            general_lane,
            log_level,
            destroying,
            registrations,
        })
    }

    fn destroy(&self) {
        self.destroying.set(true);
        self.registrations.stop();
        self.fast_lane.close_and_join();
        self.general_lane.close_and_join();
        let deadline = Instant::now() + Duration::from_millis(SHUTDOWN_WAIT_MS);
        while self.general_lane.running_jobs() > 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        let left = self.fast_lane.running_jobs() + self.general_lane.running_jobs();
        log_msg(
            self.log_level,
            LogLevel::Info,
            &format!("destroyed; lane workers still in a handler: {left}; census {}", census_json()),
        );
    }

    fn get_valid_roots(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetValidRootsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetValidRootsResponse, Failure>> + 'static>> {
        let acct = request.rln_account_id_hex.0.into_string();
        let fut = self.invoke_lane(
            "get_valid_roots",
            Box::new(move || crate::LogosLezRlnModuleImpl.get_valid_roots(acct)),
            false,
            inv,
        );
        Box::pin(async move {
            let ans = fut.await?;
            map_resp!(ans, GetValidRootsResponse, GetValidRootsResponse_MapValue, GetValidRootsResponse_MapFailure, 1, 65536)
        })
    }

    fn get_merkle_proofs(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetMerkleProofsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetMerkleProofsResponse, Failure>> + 'static>> {
        let cfg = request.config_account_id.0.into_string();
        let leaves = request.leaf_indices_json.into_string();
        let fut = self.invoke_lane(
            "get_merkle_proofs",
            Box::new(move || crate::LogosLezRlnModuleImpl.get_merkle_proofs(cfg, leaves)),
            false,
            inv,
        );
        Box::pin(async move {
            let ans = fut.await?;
            map_resp!(ans, GetMerkleProofsResponse, GetMerkleProofsResponse_MapValue, GetMerkleProofsResponse_MapFailure, 1, 4194304)
        })
    }

    fn register_member(
        self: Rc<Self>,
        inv: Invocation,
        request: t::RegisterMemberRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::RegisterMemberResponse, Failure>> + 'static>> {
        tally("arrived", "register_member");
        if self.destroying.get() {
            tally("queue", "stopping");
            return Box::pin(async move {
                Ok(t::RegisterMemberResponse::MapFailure(t::RegisterMemberResponse_MapFailure {
                    failure: to_lez_failure(refusal(t::FailureCode::Stopping, None)),
                }))
            });
        }
        let call = RegisterCall {
            config: request.config_account_id.0.as_str().to_owned(),
            payer: request.payer_account_id.0.as_str().to_owned(),
            commitment: request.id_commitment_hex.as_str().to_owned(),
            rate_limit: request.rate_limit,
        };
        let fut = self.registrations.register(call, inv);
        Box::pin(async move {
            let o = fut.await?;
            if o.cancelled {
                return Err(Failure::new(ErrorCode::Cancelled, "register_member was cancelled"));
            }
            map_resp!(o.answer, RegisterMemberResponse, RegisterMemberResponse_MapValue, RegisterMemberResponse_MapFailure, 1, 16384)
        })
    }

    fn get_native_balance(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetNativeBalanceRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetNativeBalanceResponse, Failure>> + 'static>> {
        let acct = request.account_id.0.into_string();
        let fut = self.invoke_lane(
            "get_native_balance",
            Box::new(move || crate::LogosLezRlnModuleImpl.get_native_balance(acct)),
            false,
            inv,
        );
        Box::pin(async move {
            let ans = fut.await?;
            map_resp!(ans, GetNativeBalanceResponse, GetNativeBalanceResponse_MapValue, GetNativeBalanceResponse_MapFailure, 1, 4096)
        })
    }

    fn get_membership(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetMembershipRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetMembershipResponse, Failure>> + 'static>> {
        let cfg = request.config_account_id.0.into_string();
        let comm = request.id_commitment_hex.into_string();
        let fut = self.invoke_lane(
            "get_membership",
            Box::new(move || crate::LogosLezRlnModuleImpl.get_membership(cfg, comm)),
            false,
            inv,
        );
        Box::pin(async move {
            let ans = fut.await?;
            map_resp!(ans, GetMembershipResponse, GetMembershipResponse_MapValue, GetMembershipResponse_MapFailure, 1, 4096)
        })
    }

    fn get_registry_bounds(
        self: Rc<Self>,
        inv: Invocation,
        request: t::GetRegistryBoundsRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetRegistryBoundsResponse, Failure>> + 'static>> {
        let cfg = request.config_account_id.0.into_string();
        let fut = self.invoke_lane(
            "get_registry_bounds",
            Box::new(move || crate::LogosLezRlnModuleImpl.get_registry_bounds(cfg)),
            false,
            inv,
        );
        Box::pin(async move {
            let ans = fut.await?;
            map_resp!(ans, GetRegistryBoundsResponse, GetRegistryBoundsResponse_MapValue, GetRegistryBoundsResponse_MapFailure, 1, 4096)
        })
    }

    fn wallet_status(
        self: Rc<Self>,
        inv: Invocation,
        _request: t::WalletStatusRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::WalletStatusResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            "wallet_status",
            Box::new(|| crate::LogosLezRlnModuleImpl.wallet_status()),
            true,
            inv,
        );
        Box::pin(async move {
            let ans = fut.await?;
            map_resp!(ans, WalletStatusResponse, WalletStatusResponse_MapValue, WalletStatusResponse_MapFailure, 1, 8192)
        })
    }

    fn use_network(
        self: Rc<Self>,
        inv: Invocation,
        request: t::UseNetworkRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::UseNetworkResponse, Failure>> + 'static>> {
        let reference = request.reference.into_string();
        let fut = self.invoke_lane(
            "use_network",
            Box::new(move || crate::LogosLezRlnModuleImpl.use_network(reference)),
            true,
            inv,
        );
        Box::pin(async move {
            let ans = fut.await?;
            map_resp!(ans, UseNetworkResponse, UseNetworkResponse_MapValue, UseNetworkResponse_MapFailure, 1, 8192)
        })
    }

    fn get_fee_state(
        self: Rc<Self>,
        inv: Invocation,
        _request: t::GetFeeStateRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::GetFeeStateResponse, Failure>> + 'static>> {
        let fut = self.invoke_lane(
            "get_fee_state",
            Box::new(|| crate::LogosLezRlnModuleImpl.get_fee_state()),
            false,
            inv,
        );
        Box::pin(async move {
            let ans = fut.await?;
            map_resp!(ans, GetFeeStateResponse, GetFeeStateResponse_MapValue, GetFeeStateResponse_MapFailure, 1, 16384)
        })
    }

    fn check_registry(
        self: Rc<Self>,
        inv: Invocation,
        request: t::CheckRegistryRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::CheckRegistryResponse, Failure>> + 'static>> {
        let cfg = request.config_account_id.0.into_string();
        let fut = self.invoke_lane(
            "check_registry",
            Box::new(move || crate::LogosLezRlnModuleImpl.check_registry(cfg)),
            false,
            inv,
        );
        Box::pin(async move {
            let ans = fut.await?;
            map_resp!(ans, CheckRegistryResponse, CheckRegistryResponse_MapValue, CheckRegistryResponse_MapFailure, 1, 8192)
        })
    }
}

#[cfg(test)]
mod home_tests;
#[cfg(test)]
#[allow(unsafe_code)] // the invocations
mod payer_tests;
#[cfg(test)]
mod reply_tests;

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
