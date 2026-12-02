//! The provisioning pass against a scripted lez_rln_module (DECISIONS G556): what ends it, what
//! it waits through, and what it registers. A pass reads again every 5 s (`TICK`).

use super::*;
use crate::logos_module::{set_lez_dispatch_for_test, LezDone, LezOp};
use crate::sealed_store::store::Store;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, MutexGuard};

const PAYER: &str = "efefefef";
const RATE: u64 = 5;
/// 5 x 1000, and (10M x 9 + 100k x 1) x 2 from the quote below.
const REQUIRED: &str = "180205000";

type Reply = Result<&'static str, &'static str>;

/// lez_rln_module's side: each method answers its script in order and stays on the last entry.
struct Lez {
    script: Mutex<HashMap<&'static str, VecDeque<Reply>>>,
    calls: Mutex<Vec<(&'static str, String)>>,
}

impl Lez {
    /// A wallet that is ready and a payer that holds enough.
    fn new() -> Arc<Self> {
        let lez = Self { script: Mutex::new(HashMap::new()), calls: Mutex::new(Vec::new()) };
        for (method, reply) in [
            ("use_network", r#"{"accepted":true,"detail":"","network":"n","retry":false}"#),
            ("wallet_status", r#"{"detail":"","payer":"efefefef","ready":true,"state":"ready"}"#),
            ("check_registry", r#"{"status":"ok"}"#),
            (
                "get_registry_bounds",
                r#"{"max_rate_limit":100,"min_rate_limit":1,"price_per_unit":"1000"}"#,
            ),
            (
                "get_fee_state",
                r#"{"height":5,"next_base_fee_exec_ceiling":9,"next_base_fee_stor_ceiling":1}"#,
            ),
            ("get_native_balance", r#"{"account":"efefefef","balance":"1000000000000"}"#),
            ("register_member", r#"{"leaf_index":3,"pending":true,"tx_result":"{}"}"#),
        ] {
            lez.say(method, &[Ok(reply)]);
        }
        Arc::new(lez)
    }

    fn say(&self, method: &'static str, replies: &[Reply]) {
        crate::lock(&self.script).insert(method, replies.iter().copied().collect());
    }

    fn answer(&self, op: LezOp, done: LezDone) {
        let method = op.method_name();
        let argument = match op {
            LezOp::RegisterMember {
                config_account_id,
                payer_account_id,
                id_commitment_hex,
                rate_limit,
            } => {
                assert_eq!(id_commitment_hex.len(), 64);
                format!("{config_account_id}/{payer_account_id}/{rate_limit}")
            }
            _ => String::new(),
        };
        crate::lock(&self.calls).push((method, argument));
        let reply = {
            let mut script = crate::lock(&self.script);
            let replies = script.get_mut(method).expect("a scripted method");
            if replies.len() > 1 {
                replies.pop_front().unwrap()
            } else {
                replies[0]
            }
        };
        done(reply.map(str::to_owned).map_err(str::to_owned));
    }

    fn count(&self, method: &str) -> usize {
        crate::lock(&self.calls).iter().filter(|(m, _)| *m == method).count()
    }
}

/// The crate's globals for one pass: the test lock, a store of its own, the scripted lez, and
/// workers that have neither started nor stopped.
struct World {
    lez: Arc<Lez>,
    store: Arc<Store>,
    dir: PathBuf,
    registry: String,
    _serial: MutexGuard<'static, ()>,
}

/// `tag` is also the registry's network: a network's answer is remembered for the process.
fn world(tag: &str) -> World {
    let serial = crate::lock(&crate::TEST_GLOBAL_LOCK);
    worker::reset_for_test();
    let dir = std::env::temp_dir().join(format!("rln-ensure-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = crate::publish_test_store(dir.clone());
    store.unlock("pw").expect("unlock");
    let lez = Lez::new();
    let seen = Arc::clone(&lez);
    set_lez_dispatch_for_test(Some(Arc::new(move |op, _timeout, done| seen.answer(op, done))));
    let registry = format!("logos:{tag}:{}", "ab".repeat(32));
    World { lez, store, dir, registry, _serial: serial }
}

impl Drop for World {
    fn drop(&mut self) {
        set_lez_dispatch_for_test(None);
        worker::reset_for_test();
        crate::sealed_store::store::publish(None);
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl World {
    fn pass(&self) -> (Step, String) {
        run(vec![self.registry.clone()], RATE);
        progress(&self.registry).expect("progress")
    }

    fn records(&self) -> usize {
        records_for_registry(&self.store, &registry_id::parse(&self.registry).unwrap()).len()
    }

    /// Runs a pass that must end without registering, and answers why it did.
    fn refused(&self) -> String {
        let (step, detail) = self.pass();
        assert_eq!(step, Step::Refused, "{detail}");
        assert_eq!((self.lez.count("register_member"), self.records()), (0, 0));
        detail
    }

    /// Waits for a pass on another thread to say `text`.
    fn until(&self, step: Step, text: &str) {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            let now = progress(&self.registry);
            if now.as_ref().is_some_and(|(s, d)| *s == step && d.contains(text)) {
                return;
            }
            assert!(Instant::now() < end, "{now:?}, never {step:?} {text}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

#[test]
fn a_funded_payer_registers_once_and_a_second_pass_finds_the_membership() {
    let w = world("funded");
    assert_eq!(w.pass(), (Step::Done, "submitted".to_owned()));
    let account = "ab".repeat(32);
    let sent: Vec<_> = crate::lock(&w.lez.calls)
        .iter()
        .filter(|(m, _)| *m == "register_member")
        .map(|(_, a)| a.clone())
        .collect();
    assert_eq!(sent, [format!("{account}//{RATE}")]); // its own payer pays
    let hash = {
        let records = records_for_registry(&w.store, &registry_id::parse(&w.registry).unwrap());
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].identity.rln_identifier, REGISTRY_WIDE);
        assert_eq!(records[0].cache.rate_limit, Some(RATE));
        records[0].hash.clone()
    };

    let before = crate::lock(&w.lez.calls).len();
    assert_eq!(w.pass(), (Step::Done, "membership already present".to_owned()));
    assert_eq!(crate::lock(&w.lez.calls).len(), before);

    // It is registry-wide, so another scope's register_membership answers it (I192).
    let parsed = registry_id::parse(&w.registry).unwrap();
    let options = r#"[{"key":"rate_limit","value":"5"}]"#;
    let again = register_scoped(Ok(Arc::clone(&w.store)), &parsed, &"01".repeat(32), options)
        .expect("the live membership");
    assert_eq!(again["membership_hash"], serde_json::json!(hash));
    assert_eq!(w.lez.count("register_member"), 1);
}

#[test]
fn an_unfunded_payer_is_waited_for() {
    let w = world("unfunded");
    let empty = Ok(r#"{"account":"efefefef","balance":"0"}"#);
    // A balance that cannot be read is not a zero, and does not end the wait.
    w.lez.say("get_native_balance", &[empty, Err("down")]);
    std::thread::scope(|s| {
        let pass = s.spawn(|| w.pass());
        w.until(Step::AwaitingFunding, &format!("{PAYER} needs {REQUIRED} native"));
        w.until(Step::AwaitingFunding, "it holds 0");
        let end = Instant::now() + Duration::from_secs(20);
        while w.lez.count("get_native_balance") < 2 {
            assert!(Instant::now() < end, "the failed read never came");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!((w.lez.count("register_member"), w.records()), (0, 0));
        w.lez.say("get_native_balance", &[Ok(r#"{"account":"efefefef","balance":"180205000"}"#)]);
        assert_eq!(pass.join().unwrap(), (Step::Done, "submitted".to_owned()));
    });
    assert_eq!(w.lez.count("register_member"), 1);
}

#[test]
fn a_wallet_that_is_not_up_yet_is_waited_for() {
    let w = world("pending");
    w.lez.say(
        "wallet_status",
        &[
            Err("no active route to lez_rln_module"),
            Ok(r#"{"detail":"unreachable","ready":false,"state":"pending"}"#),
            Ok(r#"{"detail":"","payer":"efefefef","ready":true,"state":"ready"}"#),
        ],
    );
    assert_eq!(w.pass(), (Step::Done, "submitted".to_owned()));
    assert_eq!(w.lez.count("wallet_status"), 4); // and once more for the payer's name
}

#[test]
fn a_wallet_that_failed_ends_the_pass() {
    let w = world("walletfailed");
    w.lez.say("wallet_status", &[Ok(r#"{"detail":"no sequencer","state":"failed"}"#)]);
    assert!(w.refused().contains("no sequencer"));
    assert_eq!(crate::lock(&w.lez.calls).len(), 1);
}

#[test]
fn a_registry_that_is_not_there_ends_the_pass_and_an_outage_does_not() {
    let w = world("registry");
    for (status, reply) in [
        ("not_deployed", r#"{"detail":"d","status":"not_deployed"}"#),
        ("wrong_generation", r#"{"detail":"d","status":"wrong_generation"}"#),
        ("unexpected_layout", r#"{"detail":"d","status":"unexpected_layout"}"#),
        ("network_conflict", r#"{"detail":"d","status":"network_conflict"}"#),
        ("invalid", r#"{"detail":"d","status":"invalid"}"#),
    ] {
        w.lez.say("check_registry", &[Ok(reply)]);
        assert!(w.refused().contains(status));
        assert_eq!(w.lez.count("get_registry_bounds"), 0);
    }
    w.lez.say("check_registry", &[Ok(r#"{"detail":"d","status":"unreachable"}"#)]);
    assert_eq!(w.pass().0, Step::Done);
}

#[test]
fn a_refused_network_ends_the_pass() {
    let w = world("refusednet");
    let refusal = r#"{"accepted":false,"detail":"serves another","network":"n","retry":false}"#;
    w.lez.say("use_network", &[Ok(refusal)]);
    assert!(w.refused().contains("serves another"));
}

#[test]
fn a_price_that_cannot_be_read_ends_the_pass() {
    let w = world("price");
    w.lez.say("get_registry_bounds", &[Ok(r#"{"max_rate_limit":100,"min_rate_limit":1}"#)]);
    assert!(w.refused().contains("price_per_unit"));
    w.lez.say("get_registry_bounds", &[Ok("")]); // the sibling's failure
    assert!(w.refused().contains("get_registry_bounds"));
}

#[test]
fn without_a_fee_quote_the_fixed_reserve_is_waited_for() {
    let w = world("noquote");
    w.lez.say("get_fee_state", &[Ok("")]);
    w.lez.say("get_native_balance", &[Ok(r#"{"account":"efefefef","balance":"646404999"}"#)]);
    std::thread::scope(|s| {
        let pass = s.spawn(|| w.pass());
        w.until(Step::AwaitingFunding, "needs 646405000 native");
        w.until(Step::AwaitingFunding, "it holds 646404999");
        w.lez.say("get_native_balance", &[Ok(r#"{"account":"efefefef","balance":"646405000"}"#)]);
        assert_eq!(pass.join().unwrap().0, Step::Done);
    });
}

#[test]
fn a_refused_registration_ends_the_pass_and_a_locked_keystore_says_so() {
    let w = world("registration");
    w.store.lock();
    assert_eq!(w.pass(), (Step::AwaitingFunding, "keystore locked".to_owned()));
    assert_eq!((w.lez.count("register_member"), w.records()), (0, 0));

    w.store.unlock("pw").expect("unlock");
    w.lez.say(
        "get_registry_bounds",
        &[Ok(r#"{"max_rate_limit":4,"min_rate_limit":1,"price_per_unit":"1"}"#)],
    );
    assert!(w.refused().contains("outside registry bounds [1, 4]"));

    // No submission at all: the record says so, and is not live.
    let bounds = r#"{"max_rate_limit":100,"min_rate_limit":1,"price_per_unit":"1"}"#;
    w.lez.say("get_registry_bounds", &[Ok(bounds)]);
    w.lez.say("register_member", &[Err("no active route to lez_rln_module")]);
    let (step, detail) = w.pass();
    assert_eq!(step, Step::Refused, "{detail}");
    let records = records_for_registry(&w.store, &registry_id::parse(&w.registry).unwrap());
    assert!(records.len() == 1 && !records[0].cache.state.is_live());
}

#[test]
fn a_quarantined_membership_is_not_replaced() {
    let mut w = world("quarantined");
    assert_eq!(w.pass().0, Step::Done);
    worker::reset_for_test(); // the confirmation poller
    w.store.close();
    std::fs::remove_file(w.dir.join(crate::sealed_store::format::ALLOCATIONS_FILE)).unwrap();
    w.store = crate::publish_test_store(w.dir.clone());
    let (step, detail) = w.pass();
    assert!(step == Step::Refused && detail.contains("is quarantined"), "{detail}");
    assert_eq!((w.lez.count("register_member"), w.records()), (1, 1));
}

#[test]
fn a_stop_and_a_later_pass_end_a_waiting_one() {
    let w = world("superseded");
    w.lez.say("get_native_balance", &[Ok(r#"{"account":"efefefef","balance":"0"}"#)]);
    for end_it in [(|| worker::stop()) as fn(), || {
        EPOCH.fetch_add(1, Ordering::SeqCst);
    }] {
        worker::reset_for_test();
        record(&w.registry, Step::WaitingForWallet, "");
        std::thread::scope(|s| {
            let pass = s.spawn(|| w.pass());
            w.until(Step::AwaitingFunding, "it holds 0");
            end_it();
            let calls = crate::lock(&w.lez.calls).len();
            w.lez.say(
                "get_native_balance",
                &[Ok(r#"{"account":"efefefef","balance":"1000000000"}"#)],
            );
            pass.join().unwrap();
            assert_eq!(crate::lock(&w.lez.calls).len(), calls);
        });
        w.lez.say("get_native_balance", &[Ok(r#"{"account":"efefefef","balance":"0"}"#)]);
    }
    assert_eq!((w.lez.count("register_member"), w.records()), (0, 0));
}
