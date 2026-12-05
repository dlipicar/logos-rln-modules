//! Registrations, one in flight at a time (DECISIONS G652 to G655): the queue alone, on a module
//! thread and a lane of its own, over a fake crate. The bounds are short, and the checks leave
//! wide margins either side of each, so a loaded builder does not turn a bound into a race.

use super::*;
use sdk::abi::{LogosProviderInvocation, LOGOS_ASYNC_PROVIDER_ABI_VERSION};
use sdk::async_provider::OutstandingInvocations;
use sdk::executor::ConfinedExecutor;
use sdk::panic::FailState;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::task::Wake;
use t::FailureCode as Code;

// base58.rs's own vector, from a live deployment descriptor.
const PAYER_B58: &str = "FqNyaKjaeUxjMxJszC88Z6SUUL8pxBgN6qRHC4ZsJjgn";
const PAYER_HEX: &str = "dc6857ef4236ef416fb6357c1f9988a7c7558b07492d7284c411b3864a1fccf3";

/// For the cases about the two bounds.
const SHORT: Timing = Timing {
    wait_bound: Duration::from_secs(1),
    hold_bound: Duration::from_secs(4),
    poll_every: Duration::from_millis(50),
    max_waiters: 2,
};
/// For the others: no bound is near.
const ROOMY: Timing =
    Timing { wait_bound: Duration::from_secs(60), hold_bound: Duration::from_secs(120), ..SHORT };
/// For a hold that ends by time while a waiter is well inside its bound.
const LATE: Timing = Timing { hold_bound: Duration::from_millis(1500), ..ROOMY };

/// How long a test waits for something that must happen.
const HUNG: Duration = Duration::from_secs(20);

/// The crate and its chain. A repeat gets the same text, as the crate shares its in-flight reply.
#[derive(Default)]
struct Fake {
    /// Every `register_member` that reached the crate, in order.
    sent: Vec<RegisterCall>,
    /// `register_member`'s reply by commitment; `pending` otherwise.
    answers: BTreeMap<String, String>,
    /// Commitments whose membership has landed.
    on_chain: BTreeSet<String>,
    /// `get_membership` calls.
    polls: usize,
    /// While set, `register_member` does not return.
    hold_sends: bool,
}

type SharedFake = Arc<(Mutex<Fake>, Condvar)>;

fn pending_reply(commitment: &str) -> String {
    json!({ "leaf_index": 0, "pending": true, "tx_result": commitment }).to_string()
}

fn calls_of(fake: &SharedFake) -> QueueCalls {
    let (sends, reads) = (Arc::clone(fake), Arc::clone(fake));
    QueueCalls {
        register_member: Arc::new(move |call| {
            let (lock, cv) = &*sends;
            let mut f = lock.lock().unwrap();
            f.sent.push(call.clone());
            cv.notify_all();
            while f.hold_sends {
                f = cv.wait(f).unwrap();
            }
            let answer = f.answers.get(&call.commitment).cloned();
            answer.unwrap_or_else(|| pending_reply(&call.commitment))
        }),
        get_membership: Arc::new(move |_config, commitment| {
            let mut f = reads.0.lock().unwrap();
            f.polls += 1;
            json!({ "registered": f.on_chain.contains(&commitment) }).to_string()
        }),
    }
}

thread_local! {
    /// The module thread's queue.
    static QUEUE: RefCell<Option<Rc<PayerQueue>>> = const { RefCell::new(None) };
}

fn on_queue<R>(f: impl FnOnce(&Rc<PayerQueue>) -> R) -> R {
    QUEUE.with(|q| f(q.borrow().as_ref().expect("the module thread's queue")))
}

/// One queue on its own module thread.
struct Rig {
    exec: ConfinedExecutor,
    lane: Arc<LanePool>,
    outstanding: Arc<OutstandingInvocations>,
    fake: SharedFake,
}

/// One caller of `register_member`.
struct Caller {
    raw: usize,
    outstanding: Arc<OutstandingInvocations>,
    rx: mpsc::Receiver<Result<SendOutcome, Failure>>,
    got: RefCell<Option<Result<SendOutcome, Failure>>>,
}

impl Caller {
    fn ended(&self) -> bool {
        if self.got.borrow().is_none() {
            *self.got.borrow_mut() = self.rx.try_recv().ok();
        }
        self.got.borrow().is_some()
    }

    fn end(self) -> Result<SendOutcome, Failure> {
        let got = self.got.take();
        got.unwrap_or_else(|| self.rx.recv_timeout(HUNG).expect("the call has not ended"))
    }

    fn outcome(self) -> SendOutcome {
        self.end().expect("an outcome")
    }

    fn refused(self) -> Failure {
        self.end().err().expect("a failure")
    }

    /// The Runtime's `request_cancel`.
    fn cancel(&self) {
        self.outstanding.request_cancel(self.raw as *mut LogosProviderInvocation);
    }
}

unsafe extern "C" fn no_complete(
    _: *mut LogosProviderInvocation,
    _: sdk::abi::LogosResult,
    _: *const u8,
    _: usize,
    _: sdk::abi::LogosResponseOwner,
) {
}
unsafe extern "C" fn no_release(_: *mut LogosProviderInvocation) {}

impl Rig {
    fn new(timing: Timing) -> Self {
        let fail_state = Arc::new(FailState::new());
        let exec = ConfinedExecutor::start("payers", Arc::clone(&fail_state)).unwrap();
        let config = LaneConfig {
            name: "payers".into(),
            workers: GENERAL_WORKERS,
            queue_bound: LANE_QUEUE_BOUND,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Detach,
        };
        let lane = LanePool::new(config, fail_state, None).unwrap();
        let fake = SharedFake::default();
        let (l, calls) = (Arc::clone(&lane), calls_of(&fake));
        exec.run_sync(move || {
            let queue = PayerQueue::with(l, Rc::new(Cell::new(false)), timing, calls);
            QUEUE.with(|q| *q.borrow_mut() = Some(queue));
        });
        Rig { exec, lane, outstanding: Arc::default(), fake }
    }

    fn register(&self, call: RegisterCall) -> Caller {
        // Leaked: the invocation outlives its call, whenever that ends.
        let raw: *mut LogosProviderInvocation = Box::leak(Box::new(LogosProviderInvocation {
            abi_version: LOGOS_ASYNC_PROVIDER_ABI_VERSION,
            struct_size: size_of::<LogosProviderInvocation>(),
            method: c"register_member".as_ptr(),
            params_cbor: std::ptr::null(),
            params_cbor_len: 0,
            context: std::ptr::null(),
            complete: Some(no_complete),
            execution_release: Some(no_release),
        }));
        // SAFETY: `raw` is valid and never freed.
        let inv = unsafe { Invocation::for_async(raw, Arc::clone(&self.outstanding)) };
        self.outstanding.register(raw, inv.clone());
        let (tx, rx) = mpsc::channel();
        self.exec.run_sync(move || {
            let fut = on_queue(|q| q.register(call, inv));
            spawn_local(async move {
                let _ = tx.send(fut.await);
            });
        });
        Caller {
            raw: raw as usize,
            outstanding: Arc::clone(&self.outstanding),
            rx,
            got: RefCell::default(),
        }
    }

    fn held(&self) -> bool {
        self.exec.run_sync(|| on_queue(|q| !q.state.borrow().holder.is_empty())).unwrap()
    }

    fn waiting(&self) -> usize {
        self.exec.run_sync(|| on_queue(|q| q.state.borrow().waiters.len())).unwrap()
    }

    fn stop(&self) {
        self.exec.run_sync(|| on_queue(|q| q.stop()));
    }

    fn fake<R>(&self, f: impl FnOnce(&mut Fake) -> R) -> R {
        let r = f(&mut self.fake.0.lock().unwrap());
        self.fake.1.notify_all();
        r
    }

    fn lands(&self, n: u8) {
        self.fake(|f| f.on_chain.insert(commitment(n)));
    }

    /// The commitments the crate was asked to register, in order.
    fn sent(&self) -> Vec<String> {
        self.fake(|f| f.sent.iter().map(|c| c.commitment.clone()).collect())
    }

    fn polls(&self) -> usize {
        self.fake(|f| f.polls)
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.fake.0.lock().unwrap_or_else(|e| e.into_inner()).hold_sends = false;
        self.fake.1.notify_all();
        self.stop();
        self.lane.close_and_join();
        self.exec.shutdown_and_join();
    }
}

fn commitment(n: u8) -> String {
    format!("{n:064x}")
}

fn call(n: u8) -> RegisterCall {
    RegisterCall {
        config: "aa".repeat(32),
        payer: PAYER_HEX.into(),
        commitment: commitment(n),
        rate_limit: 1,
    }
}

fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

#[track_caller]
fn until(what: &str, mut f: impl FnMut() -> bool) {
    let end = Instant::now() + HUNG;
    while !f() {
        assert!(Instant::now() < end, "never: {what}");
        pause(5);
    }
}

fn detail(o: &SendOutcome) -> &str {
    let r = o.answer.as_ref().expect_err("a refusal");
    r.detail.as_deref().unwrap_or_default()
}

fn code(o: &SendOutcome) -> Code {
    o.answer.as_ref().expect_err("a refusal").code.clone()
}

/// The bounds the module runs with (G652).
#[test]
fn the_modules_bounds() {
    assert_eq!((TIMING.wait_bound.as_secs(), TIMING.hold_bound.as_secs()), (150, 300));
    assert_eq!((TIMING.poll_every.as_secs(), TIMING.max_waiters), (2, 4));
}

/// [G654] An identity is its account and commitment, read as the crate reads them.
#[test]
fn every_spelling_of_an_account_is_one_key() {
    let upper = PAYER_HEX.to_ascii_uppercase();
    let spellings =
        [PAYER_HEX.to_owned(), format!("0X{upper}"), format!("  0x{PAYER_HEX} "), upper];
    for text in spellings {
        assert_eq!(account_key(&text), PAYER_HEX, "{text}");
    }
    assert_eq!(account_key(&format!(" {PAYER_B58}\t")), PAYER_HEX);
    // base58.rs's leading-zero case: 31 zero bytes, then 7.
    let leading = format!("{}8", "1".repeat(31));
    assert_eq!(account_key(&leading), format!("{}07", "00".repeat(31)));
    // The crate's own refusals: outside the alphabet, or more than 32 bytes.
    for bad in ["0", "O", "I", "l"] {
        assert_eq!(account_key(&format!("{bad}{}", &PAYER_B58[1..])), "");
    }
    assert_eq!(account_key(&"z".repeat(50)), "");
    // The same answers as the crate's own decoder.
    for text in [PAYER_B58, &leading, "not an account", &"z".repeat(50)] {
        let theirs = crate::base58::decode32(text).map(|b| crate::rln_core::bytes_to_hex(&b));
        assert_eq!(base58_account(text), theirs.unwrap_or_default(), "{text}");
    }
    assert_eq!(
        commitment_key(&format!("0x{}", commitment(0xab).to_ascii_uppercase())),
        commitment(0xab)
    );
}

#[test]
fn one_registration_is_sent_once_and_holds_the_payer() {
    let rig = Rig::new(ROOMY);
    let o = rig.register(call(1)).outcome();
    assert_eq!(o.answer.unwrap(), pending_reply(&commitment(1)));
    assert!(o.sent == Sent::Registration && rig.held());
    until("a poll", || rig.polls() > 1);
    assert_eq!(rig.sent(), [commitment(1)]);
}

#[test]
fn a_waiter_is_answered_failed_at_the_bound_and_never_sent() {
    let rig = Rig::new(SHORT);
    rig.register(call(1)).outcome();
    let began = Instant::now();
    let b = rig.register(call(2));
    pause(300);
    assert!(!b.ended() && rig.waiting() == 1);
    let o = b.outcome();
    assert!((1000..2500).contains(&began.elapsed().as_millis()), "{:?}", began.elapsed());
    assert_eq!(code(&o), Code::Failed);
    assert_eq!(
        detail(&o),
        "an earlier registration from this payer is not confirmed after 1 s; this one waited and \
         nothing was sent"
    );
    assert!(o.sent == Sent::Nothing && rig.waiting() == 0);
    assert_eq!(rig.sent().len(), 1);
}

#[test]
fn the_bound_never_frees_the_payer_and_the_holds_end_does() {
    let rig = Rig::new(SHORT);
    let began = Instant::now();
    rig.register(call(1)).outcome();
    assert_eq!(code(&rig.register(call(2)).outcome()), Code::Failed); // at 1 s
    assert!(rig.held() && rig.polls() > 0);
    assert_eq!(code(&rig.register(call(3)).outcome()), Code::Failed); // at 2 s
    assert_eq!(rig.sent().len(), 1);
    until("the hold's end", || !rig.held());
    assert!((4000..5500).contains(&began.elapsed().as_millis()), "{:?}", began.elapsed());
    rig.register(call(4)).outcome();
    assert_eq!(rig.sent(), [commitment(1), commitment(4)]);
}

#[test]
fn a_registration_that_lands_frees_the_payer_for_the_waiter() {
    let rig = Rig::new(ROOMY);
    rig.register(call(1)).outcome();
    let b = rig.register(call(2));
    pause(200);
    assert!(!b.ended() && rig.sent().len() == 1);
    rig.lands(1);
    assert_eq!(b.outcome().answer.unwrap(), pending_reply(&commitment(2)));
    assert!(rig.sent().len() == 2 && rig.held());
}

#[test]
fn a_hold_that_ends_by_time_sends_the_waiter() {
    let rig = Rig::new(LATE);
    let began = Instant::now();
    rig.register(call(1)).outcome();
    let b = rig.register(call(2));
    pause(300);
    assert!(!b.ended() && rig.sent().len() == 1 && rig.held());
    let o = b.outcome();
    assert!((1500..6000).contains(&began.elapsed().as_millis()), "{:?}", began.elapsed());
    assert_eq!(o.answer.unwrap(), pending_reply(&commitment(2)));
    assert!(o.sent == Sent::Registration && rig.polls() > 0);
    assert_eq!(rig.sent(), [commitment(1), commitment(2)]);
}

#[test]
fn a_reply_that_says_nothing_was_sent_frees_the_payer_at_once() {
    let rig = Rig::new(ROOMY);
    rig.fake(|f| {
        f.answers.insert(commitment(1), r#"{"error":"insufficient_balance: x"}"#.into());
        f.answers.insert(commitment(2), r#"{"leaf_index":3,"already_registered":true}"#.into());
        f.answers.insert(commitment(3), String::new());
    });
    assert_eq!(code(&rig.register(call(1)).outcome()), Code::InsufficientBalance);
    assert!(!rig.held());
    assert!(rig.register(call(2)).outcome().answer.is_ok() && !rig.held());
    assert_eq!(code(&rig.register(call(3)).outcome()), Code::Failed);
    assert!(!rig.held());
    rig.register(call(4)).outcome();
    assert!(rig.sent().len() == 4 && rig.held());
}

#[test]
fn a_reply_that_does_not_say_what_was_sent_holds_the_payer() {
    for (reply, refused) in [
        (format!("{{\"pad\":\"{}\"}}", "x".repeat(16_384)), Some(Code::TooLarge)),
        ("not json".to_owned(), Some(Code::Failed)),
        (r#"{"leaf_index":0}"#.to_owned(), None),
    ] {
        let rig = Rig::new(ROOMY);
        rig.fake(|f| f.answers.insert(commitment(1), reply));
        let o = rig.register(call(1)).outcome();
        assert_eq!(o.answer.err().map(|r| r.code), refused);
        assert!(o.sent == Sent::Unknown && rig.held());
    }
}

/// [G653] The queue owns the send and its reply.
#[test]
fn a_caller_cancelled_after_the_dispatch_is_cancelled_and_the_reply_still_holds() {
    let rig = Rig::new(ROOMY);
    rig.fake(|f| f.hold_sends = true);
    let a = rig.register(call(1));
    until("the send", || rig.sent().len() == 1);
    a.cancel();
    assert_eq!(a.refused().code(), ErrorCode::Cancelled);
    rig.fake(|f| f.hold_sends = false);
    until("a poll", || rig.polls() > 0);
    assert!(rig.held());
    let b = rig.register(call(2));
    pause(200);
    assert!(!b.ended() && rig.sent().len() == 1);
    rig.lands(1);
    b.outcome();
    assert_eq!(rig.sent(), [commitment(1), commitment(2)]);
}

#[test]
fn a_cancelled_waiter_leaves_the_queue_and_never_sends() {
    let rig = Rig::new(ROOMY);
    rig.register(call(1)).outcome();
    let b = rig.register(call(2));
    assert_eq!(rig.waiting(), 1);
    b.cancel();
    assert_eq!(b.refused().code(), ErrorCode::Cancelled);
    assert_eq!(rig.waiting(), 0);
    rig.lands(1);
    until("the payer free", || !rig.held());
    pause(200);
    assert_eq!(rig.sent().len(), 1);
}

#[test]
fn a_waiter_two_callers_share_stays_while_one_is_left() {
    let rig = Rig::new(ROOMY);
    rig.register(call(1)).outcome();
    let b1 = rig.register(call(2));
    let spelled = format!("0x{}", commitment(2).to_ascii_uppercase());
    let b2 = rig.register(RegisterCall { commitment: spelled, ..call(2) });
    assert_eq!(rig.waiting(), 1);
    b1.cancel();
    assert_eq!(b1.refused().code(), ErrorCode::Cancelled);
    assert_eq!(rig.waiting(), 1);
    rig.lands(1);
    assert_eq!(b2.outcome().answer.unwrap(), pending_reply(&commitment(2)));
    assert_eq!(rig.sent().len(), 2);
}

/// [G654] The fee is the module's payer's, so every payer a request names shares the queue.
#[test]
fn every_payer_shares_the_one_queue_in_turn() {
    let rig = Rig::new(Timing { max_waiters: 4, ..ROOMY });
    rig.register(call(1)).outcome();
    let payers = [
        format!("0X{}", PAYER_HEX.to_ascii_uppercase()),
        PAYER_B58.to_owned(),
        String::new(),
        format!("ee{}", "00".repeat(31)),
    ];
    let callers: Vec<Caller> = (2u8..)
        .zip(&payers)
        .map(|(n, payer)| rig.register(RegisterCall { payer: payer.clone(), ..call(n) }))
        .collect();
    pause(200);
    assert!(rig.waiting() == 4 && rig.sent().len() == 1);
    assert!(callers.iter().all(|c| !c.ended()));
    // In arrival order, each sent as it was given: the crate resolves the payer.
    for (n, (caller, payer)) in (1u8..).zip(callers.into_iter().zip(&payers)) {
        rig.lands(n);
        caller.outcome();
        assert_eq!(&rig.fake(|f| f.sent.last().unwrap().payer.clone()), payer);
    }
    assert_eq!(rig.sent(), (1..=5).map(commitment).collect::<Vec<_>>());
}

#[test]
fn one_identity_at_once_is_one_send_and_one_answer() {
    let rig = Rig::new(ROOMY);
    rig.fake(|f| f.hold_sends = true);
    let a = rig.register(call(1));
    until("the send", || rig.sent().len() == 1);
    let config = format!("0x{}", "AA".repeat(32));
    let b = rig.register(RegisterCall { config, ..call(1) });
    pause(100);
    rig.fake(|f| f.hold_sends = false);
    assert_eq!(a.outcome().answer.unwrap(), b.outcome().answer.unwrap());
    assert_eq!(rig.sent().len(), 1);
}

/// [G653] The crate's shared in-flight reply sent nothing, so the hold is as it was.
#[test]
fn a_repeat_for_the_holder_is_sent_at_once_and_leaves_the_hold() {
    let rig = Rig::new(SHORT);
    let began = Instant::now();
    let first = rig.register(call(1)).outcome();
    pause(2000);
    let again = rig.register(call(1)).outcome();
    assert!(began.elapsed() < Duration::from_secs(3));
    assert_eq!(again.answer.unwrap(), first.answer.unwrap());
    assert_eq!(rig.sent().len(), 2);
    // 4 s after the first send, not 4 s after the repeat.
    until("the hold's end", || !rig.held());
    assert!((4000..5500).contains(&began.elapsed().as_millis()), "{:?}", began.elapsed());
}

/// [G653] The failed send may have left, so it holds; its repeat is the stored reply again.
#[test]
fn a_send_the_wallet_failed_is_failed_and_holds_to_the_holds_end() {
    let rig = Rig::new(SHORT);
    let result = json!({ "error": "wallet_ffi error 7", "success": false, "tx_hash": "" });
    let reply = json!({ "leaf_index": 0, "tx_result": result.to_string(), "pending": true });
    rig.fake(|f| f.answers.insert(commitment(1), reply.to_string()));
    let began = Instant::now();
    let a = rig.register(call(1)).outcome();
    assert!(code(&a) == Code::Failed && detail(&a).contains("wallet_ffi error 7"));
    assert!(a.sent == Sent::Registration && rig.held());
    let b = rig.register(call(2)).outcome(); // at 1 s
    assert!(detail(&b).contains("not confirmed") && rig.sent().len() == 1 && rig.held());
    pause(1000);
    let again = rig.register(call(1)).outcome();
    assert_eq!(detail(&again), detail(&a));
    assert_eq!(rig.sent().len(), 2);
    until("the hold's end", || !rig.held());
    assert!((4000..5500).contains(&began.elapsed().as_millis()), "{:?}", began.elapsed());
}

#[test]
fn a_full_queue_answers_failed_and_a_waiting_identity_still_joins() {
    let rig = Rig::new(ROOMY);
    rig.register(call(1)).outcome();
    let (b, c) = (rig.register(call(2)), rig.register(call(3)));
    let d = rig.register(call(4)).outcome();
    assert!(code(&d) == Code::Failed && d.sent == Sent::Nothing);
    assert_eq!(detail(&d), "2 registrations already wait; nothing was sent");
    let e = rig.register(call(3));
    pause(100);
    assert!(!e.ended() && rig.waiting() == 2 && rig.sent().len() == 1);
    // The holder's own identity is never refused: it shares the crate's reply.
    assert!(rig.register(call(1)).outcome().answer.is_ok());
    assert_eq!(rig.sent().len(), 2);
    rig.lands(1);
    b.outcome();
    rig.lands(2);
    assert_eq!(c.outcome().answer.unwrap(), e.outcome().answer.unwrap());
    assert_eq!(rig.sent().len(), 4);
}

/// [G655] The queue is stopped first: every caller is answered, the crate's handler runs on and
/// its reply is dropped, and nothing of the queue is left on the module thread.
#[test]
fn stop_answers_every_caller_and_leaves_no_task() {
    let rig = Rig::new(ROOMY);
    rig.fake(|f| f.hold_sends = true);
    let a = rig.register(call(1));
    let b = rig.register(call(2));
    until("the send", || rig.sent().len() == 1);
    assert_eq!(rig.waiting(), 1);
    let began = Instant::now();
    rig.stop();
    assert!(began.elapsed() < Duration::from_secs(1));
    // The sent call is cancelled, and its record does not say that nothing was sent (G655).
    let (a, b) = (a.outcome(), b.outcome());
    assert!(a.cancelled, "the sent call was answered {:?}", code(&a));
    assert!(a.sent == Sent::Unknown);
    assert!(code(&b) == Code::Stopping && !b.cancelled && b.sent == Sent::Nothing);
    until("the queue's tasks ended", || rig.exec.live_tasks() == 0);
    assert_eq!(rig.lane.running_jobs(), 1);
    assert_eq!(code(&rig.register(call(3)).outcome()), Code::Stopping);
    rig.fake(|f| f.hold_sends = false);
    until("the crate's handler", || rig.lane.running_jobs() == 0);
    assert!(rig.sent().len() == 1 && rig.polls() == 0);
}

#[test]
fn stop_while_the_payer_is_held_and_polled_ends_the_polls() {
    let rig = Rig::new(ROOMY);
    rig.register(call(1)).outcome();
    until("a poll", || rig.polls() > 1);
    rig.stop();
    until("the queue's tasks ended", || rig.exec.live_tasks() == 0);
    until("no read in flight", || rig.lane.running_jobs() == 0);
    let polls = rig.polls();
    pause(300);
    assert_eq!(rig.polls(), polls);
}

/// The poll, the hold's end and the 150 s bound (G652) all come from the timer, so a deadline set
/// while the timer wakes another is kept.
#[test]
fn the_timer_keeps_a_deadline_set_while_it_wakes_another() {
    struct Woken(mpsc::Sender<()>);
    impl Wake for Woken {
        fn wake(self: Arc<Self>) {
            let _ = self.0.send(());
        }
    }
    struct SetsAnother(Arc<TimerHub>, Mutex<Option<Waker>>);
    impl Wake for SetsAnother {
        fn wake(self: Arc<Self>) {
            let next = self.1.lock().unwrap().take().expect("woken once");
            self.0.register(Instant::now() + Duration::from_millis(20), next);
        }
    }
    let hub = TimerHub::new();
    let (tx, rx) = mpsc::channel();
    let next = Waker::from(Arc::new(Woken(tx)));
    let first = Arc::new(SetsAnother(Arc::clone(&hub), Mutex::new(Some(next))));
    hub.register(Instant::now() + Duration::from_millis(20), Waker::from(first));
    let woken = rx.recv_timeout(Duration::from_secs(5));
    hub.stop();
    woken.expect("the second deadline was lost");
}
