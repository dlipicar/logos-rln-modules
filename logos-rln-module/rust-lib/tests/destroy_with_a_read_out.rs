//! The lanes, and `_destroy` with lez_rln_module's reads outstanding (DECISIONS G554): the calls
//! to lez that wait are failed first, so no lane worker is left in a handler.

mod support;
use std::time::Duration;
use support::*;

#[test]
fn the_outstanding_reads_are_failed_and_the_lanes_end() {
    let m = Module::start(false, None);
    let held = held_registry();
    hold("get_merkle_proofs", &"cd".repeat(32));
    let read = || m.call("get_merkle_proof", &[("registry_id", &held), ("leaf_index", "1")]);
    let out: Vec<_> = (0..4).map(|_| read()).collect();
    until("the general lane is full", 20, || calls("get_merkle_proofs") == 4);
    // The fast lane is served, and the general one is not.
    let queued = m.call("lock_keystore", &[]);
    assert_eq!(m.scoped("get_epoch_quota", &[("timestamp", &now())]).value()["success"], true);
    assert!(!queued.answered() && out.iter().all(|o| !o.answered()));

    let (took, left, census) = m.destroy();
    assert_eq!(left, 0, "{took:?} {census}");
    assert!(took < Duration::from_secs(1), "{took:?}");
    assert!(queued.answered() && out.iter().all(|o| o.answered()));
    assert_eq!(census["entered"]["get_merkle_proof"], 4, "{census}");
    assert!(census["entered"]["lock_keystore"].is_null(), "{census}");
}
