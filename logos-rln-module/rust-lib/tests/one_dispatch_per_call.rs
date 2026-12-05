//! The provisioning pass registers once the payer is funded (DECISIONS G556), and each of the
//! module's calls enters the crate once (I191). A second dispatch spends a second message id per
//! proof, and its `validate_proof` finds the nullifier the first one recorded.

mod support;
use support::*;

#[test]
fn every_call_enters_the_crate_once() {
    let m = Module::start(true, Some(registry()));
    m.until_unfunded();
    assert_eq!(calls("register_member"), 0);
    say("get_native_balance", balance("1000000000000"));
    let active = ("rln.membership_state_changed_event".to_owned(), "pending>active".to_owned());
    until("the membership is active", 60, || events().contains(&active));
    assert_eq!(calls("register_member"), 1);

    let held = held_registry();
    let state = m.scoped("get_membership_state", &[]).value();
    assert_eq!(state["state"], "active");
    let all = m.call("get_memberships", &[("registry_id", &registry())]).value();
    assert_eq!(all["memberships"].as_array().unwrap().len(), 1);
    // A pass's membership is registry-wide, so every scope is registered already (I192).
    let options = r#"[{"key":"rate_limit","value":"5"}]"#;
    let again = m.scoped("register_membership", &[("options_json", options)]).value();
    assert_eq!(again["membership_hash"], state["membership_hash"]);
    let chosen = m.scoped("select_membership", &[("selector_json", "{}")]).value();
    assert_eq!(chosen["membership_hash"], state["membership_hash"]);
    let path = [("registry_id", registry()), ("leaf_index", "3".to_owned())];
    m.call("get_merkle_proof", &path.each_ref().map(|(k, v)| (*k, v.as_str()))).value();
    m.call("get_valid_roots", &[("registry_id", &registry())]).value();
    assert_eq!(m.scoped("get_registry_parameters", &[]).value()["success"], true);
    assert_eq!(m.scoped("get_epoch_quota", &[("timestamp", &now())]).value()["success"], true);

    // Two proofs take the first two message ids; a proof is valid once, then a duplicate.
    let (signal, at) = (("signal_hex", "aa"), now());
    let at = ("timestamp", at.as_str());
    let proofs = [0, 1].map(|id| {
        let v = measured(&format!("generate_proof {id}"), || {
            m.scoped("generate_proof", &[signal, at]).value()["value"].clone()
        });
        assert_eq!(v["message_id"], id);
        v
    });
    let proof = proofs[0].to_string();
    let root = proofs[0]["root"].as_str().unwrap().to_owned();
    say("get_valid_roots", valid_roots(&[root]));
    let verdict = || {
        let more = [signal, at, ("proof_json", proof.as_str())];
        m.scoped("validate_proof", &more).value()["value"]["verdict"].clone()
    };
    let mut first = verdict();
    until("the module has the new root", 30, || {
        if first == "invalid" {
            std::thread::sleep(std::time::Duration::from_millis(500));
            first = verdict();
        }
        first != "invalid"
    });
    assert_eq!((first, verdict()), ("valid".into(), "duplicate".into()));

    // The keystore's, with a refusal among them.
    m.call("remember_keystore_password", &[]).failure();
    m.call("lock_keystore", &[]).value();
    let wrong = m.call("unlock_keystore", &[("password", "wrong")]);
    assert_eq!(wrong.failure(), "bad_password");
    m.call("unlock_keystore_auto", &[]).value();
    // And a call that is cancelled while lez_rln_module holds its read.
    hold("get_merkle_proofs", &"cd".repeat(32));
    let out = m.call("get_merkle_proof", &[("registry_id", &held), ("leaf_index", "1")]);
    until("the read is out", 10, || calls(&format!("get_merkle_proofs {}", "cd".repeat(32))) == 1);
    out.cancel(&m);
    assert_eq!(out.wait().0, logos_sdk::failure::ErrorCode::Cancelled);

    let made = m.made();
    assert_eq!(made.len(), 14, "{made:?}");
    let (_, _, census) = m.destroy();
    for (method, n) in &made {
        for point in ["arrived", "dispatched", "entered"] {
            assert_eq!(census[point][method], *n, "{point} {method}: {census}");
        }
    }
    assert_eq!((&census["refused"], &census["dropped"]), (&().into(), &().into()), "{census}");
    assert_eq!(calls("register_member"), 1);
}
