//! The module's translations (DECISIONS G539 to G542, G550, G553): the crate's two reply
//! dialects as the contract's results, the crate's outbound calls and lez_rln_module's answers,
//! and the configuration as the crate's `start` configuration. Nothing here runs the crate.

use super::rln_module_types::configuration::rln::ConfigRegistry;
use super::*;
use serde_json::{json, Value};
use t::{FailureClass as Class, FailureKind as Kind};

/// A choice's name as the contract has it: its CBOR text is one header byte (they are all shorter
/// than 24 bytes) and the name.
fn name<T: sdk::typed::Encode>(v: &T) -> String {
    String::from_utf8(sdk::typed::to_cbor(v)[1..].to_vec()).unwrap()
}

const CLASSES: [Class; 4] =
    [Class::NotReady, Class::Transient, Class::BudgetExhausted, Class::Permanent];

/// The crate's kinds; the module adds `stopping`, `too_large` and `malformed_reply`.
const CRATE_KINDS: [Kind; 14] = [
    Kind::UnknownRegistry,
    Kind::UnknownMembership,
    Kind::ProviderFailure,
    Kind::Locked,
    Kind::BadPassword,
    Kind::NoUsableMembership,
    Kind::AmbiguousSelection,
    Kind::InvalidArgument,
    Kind::KeychainUnavailable,
    Kind::Internal,
    Kind::NotReady,
    Kind::Transient,
    Kind::BudgetExhausted,
    Kind::Permanent,
];

fn error(class: &str, kind: &str, message: &str) -> Value {
    json!({ "class": class, "kind": kind, "message": message })
}

/// A `tstr` method's answer to the crate's text.
fn tstr(meth: &str, text: &str) -> Result<String, Refusal> {
    let raw = Some(Reply(tstr_reply(text.to_owned())));
    answer_of(meth, raw).map(|a| a.expose().clone())
}

/// A `result` method's answer to the crate's envelope.
fn envelope(meth: &str, v: Value) -> Result<String, Refusal> {
    answer_of(meth, Some(Reply(v))).map(|a| a.expose().clone())
}

fn kind(r: Result<String, Refusal>) -> Kind {
    r.expect_err("a refusal").kind
}

// -- the tstr dialect (G540) --------------------------------------------------------------------

#[test]
fn a_tstr_value_is_the_crates_text_unchanged() {
    let text = r#" {"locked": true} "#;
    assert_eq!(tstr("lock_keystore", text).ok().as_deref(), Some(text));
}

#[test]
fn an_in_band_error_keeps_its_class_and_kind_and_is_never_a_value() {
    for kind in &CRATE_KINDS {
        for class in &CLASSES {
            let e = error(&name(class), &name(kind), "why");
            let text = json!({ "error": e }).to_string();
            let r = tstr("get_membership_state", &text).expect_err("a refusal");
            assert_eq!((&r.class, &r.kind), (class, kind));
            assert_eq!(r.message.as_deref(), Some("why"));
            // The same error in the `result` dialect.
            let r = result_reply(Err(e.to_string()));
            let r = envelope("get_epoch_quota", r).expect_err("a refusal");
            assert_eq!((&r.class, &r.kind), (class, kind));
        }
    }
}

#[test]
fn an_error_off_the_crates_list_is_malformed() {
    for e in [
        error("permanent", "too_large", "m"),
        error("permanent", "stopping", "m"),
        error("permanent", "malformed_reply", "m"),
        error("fatal", "internal", "m"),
        error("permanent", "brand_new", "m"),
        json!({ "kind": "internal" }),
        json!("internal"),
    ] {
        let text = json!({ "error": e }).to_string();
        assert_eq!(kind(tstr("lock_keystore", &text)), Kind::MalformedReply, "{e}");
        let r = result_reply(Err(e.to_string()));
        assert_eq!(kind(envelope("get_epoch_quota", r)), Kind::MalformedReply, "{e}");
    }
}

#[test]
fn a_value_past_its_methods_bound_is_too_large() {
    let pad = |n: usize| json!({ "pad": "x".repeat(n) }).to_string();
    let frame = pad(0).len();
    assert!(tstr("lock_keystore", &pad(4096 - frame)).is_ok());
    let r = tstr("lock_keystore", &pad(4097 - frame)).expect_err("a refusal");
    assert_eq!((&r.class, &r.kind), (&Class::Permanent, &Kind::TooLarge));
    assert_eq!(r.message.as_deref(), Some("4097 bytes"));
    assert!(tstr("get_memberships", &pad(4097)).is_ok()); // its bound is 1 MiB
    let big = result_reply(Ok(json!({ "pad": "x".repeat(4096) })));
    assert_eq!(kind(envelope("get_registry_parameters", big)), Kind::TooLarge);
}

#[test]
fn every_method_has_its_dialect_and_bound_and_another_name_none() {
    let of = |m: &str| method_spec(m).map(|(d, bound)| (d == Dialect::Result, bound));
    for (meth, result, bound) in [
        ("unlock_keystore", false, 4096),
        ("lock_keystore", false, 4096),
        ("unlock_keystore_auto", false, 4096),
        ("remember_keystore_password", false, 4096),
        ("register_membership", false, 16_384),
        ("get_membership_state", false, 4096),
        ("get_memberships", false, 1_048_576),
        ("select_membership", false, 16_384),
        ("get_merkle_proof", false, 262_144),
        ("get_valid_roots", false, 65_536),
        ("generate_proof", true, 16_384),
        ("validate_proof", true, 16_384),
        ("get_epoch_quota", true, 4096),
        ("get_registry_parameters", true, 4096),
    ] {
        assert_eq!(of(meth), Some((result, bound)), "{meth}");
        assert_eq!(kind(answer_of(meth, None).map(|a| a.expose().clone())), Kind::Internal);
    }
    for meth in ["start", "stop", "provision_wallet_home", "nope"] {
        assert_eq!(kind(tstr(meth, "{}")), Kind::Internal, "{meth}");
    }
}

#[test]
fn a_tstr_value_that_is_not_one_json_object_is_malformed() {
    for text in [
        "",
        "[]",
        "\"text\"",
        "{} {}",
        "{\"a\":1,}",
        "{\"a\":01}",
        "{\"a\":NaN}",
        "{\"a\":\"\x01\"}",
        "not json",
    ] {
        assert_eq!(kind(tstr("lock_keystore", text)), Kind::MalformedReply, "{text}");
    }
    let number = Some(Reply(json!(7)));
    assert_eq!(
        kind(answer_of("lock_keystore", number).map(|_| String::new())),
        Kind::MalformedReply
    );
}

#[test]
fn a_rejection_object_is_invalid_argument_with_its_message() {
    let rejection = json!({ "code": "invalid_args", "message": "expected 1", "origin": "sdk" });
    for meth in ["get_memberships", "validate_proof"] {
        let r = envelope(meth, rejection.clone()).expect_err("a refusal");
        assert_eq!((r.kind, r.message.as_deref()), (Kind::InvalidArgument, Some("expected 1")));
    }
}

#[test]
fn a_message_is_cut_to_1024_bytes_at_a_character_boundary() {
    let text = json!({ "error": error("permanent", "internal", &"é".repeat(600)) }).to_string();
    let r = tstr("lock_keystore", &text).expect_err("a refusal");
    let cut = format!("{}...", "é".repeat(510));
    assert_eq!(r.message.as_deref(), Some(cut.as_str()));
    assert_eq!(to_rln_failure(r).message.unwrap().as_str(), cut);
    let r = to_rln_failure(refusal(Class::Permanent, Kind::Internal, Some(String::new())));
    assert!(r.message.is_none());
}

// -- the result dialect (G541) ------------------------------------------------------------------

#[test]
fn a_result_value_is_the_whole_success_envelope() {
    let value = json!({ "epoch_index": 7, "rate_limit": 1, "remaining": 1 });
    let want = format!(r#"{{"error":null,"success":true,"value":{value}}}"#);
    assert_eq!(envelope("get_epoch_quota", result_reply(Ok(value))).ok(), Some(want));
}

#[test]
fn an_envelope_off_its_shape_is_malformed() {
    for text in [
        r#"{"error":null,"success":true}"#,
        r#"{"error":null,"success":true,"value":{},"extra":1}"#,
        r#"{"error":"x","success":true,"value":{}}"#,
        r#"{"error":null,"success":"yes","value":{}}"#,
        r#"{"error":null,"success":true,"value":[1]}"#,
        r#"{"error":null,"success":false,"value":null}"#,
        r#"{"error":"not json","success":false,"value":null}"#,
        r#""a string""#,
    ] {
        let v: Value = serde_json::from_str(text).unwrap();
        assert_eq!(kind(envelope("get_epoch_quota", v)), Kind::MalformedReply, "{text}");
    }
}

// -- the calls to lez_rln_module (G539) ---------------------------------------------------------

#[test]
fn each_outbound_call_is_its_typed_request() {
    let (cfg, com) = ("cfg".to_owned(), "ab".to_owned());
    let op = LezOp::RegisterMember {
        config_account_id: cfg.clone(),
        payer_account_id: String::new(),
        id_commitment_hex: com.clone(),
        rate_limit: 5,
    };
    let Ok(LezCall::RegisterMember(r)) = build_lez_call(op) else { panic!("register_member") };
    assert_eq!((r.config_account_id.0.as_str(), r.payer_account_id.0.as_str()), ("cfg", ""));
    assert_eq!((r.id_commitment_hex.as_str(), r.rate_limit), ("ab", 5));
    let op =
        LezOp::GetMerkleProofs { config_account_id: cfg.clone(), leaf_indices_json: "[1]".into() };
    let Ok(LezCall::GetMerkleProofs(r)) = build_lez_call(op) else { panic!("get_merkle_proofs") };
    assert_eq!((r.config_account_id.0.as_str(), r.leaf_indices_json.as_str()), ("cfg", "[1]"));
    let op = LezOp::GetMembership { config_account_id: cfg.clone(), id_commitment_hex: com };
    let Ok(LezCall::GetMembership(r)) = build_lez_call(op) else { panic!("get_membership") };
    assert_eq!((r.config_account_id.0.as_str(), r.id_commitment_hex.as_str()), ("cfg", "ab"));
    let op = LezOp::GetValidRoots { rln_account_id_hex: "acc".into() };
    let Ok(LezCall::GetValidRoots(r)) = build_lez_call(op) else { panic!("get_valid_roots") };
    assert_eq!(r.rln_account_id_hex.0.as_str(), "acc");
    let op = LezOp::GetNativeBalance { account_id: String::new() };
    let Ok(LezCall::GetNativeBalance(r)) = build_lez_call(op) else { panic!("get_native_balance") };
    assert_eq!(r.account_id.0.as_str(), "");
    let op = LezOp::GetRegistryBounds { config_account_id: cfg.clone() };
    let Ok(LezCall::GetRegistryBounds(r)) = build_lez_call(op) else {
        panic!("get_registry_bounds")
    };
    assert_eq!(r.config_account_id.0.as_str(), "cfg");
    let op = LezOp::CheckRegistry { config_account_id: cfg };
    let Ok(LezCall::CheckRegistry(r)) = build_lez_call(op) else { panic!("check_registry") };
    assert_eq!(r.config_account_id.0.as_str(), "cfg");
    let op = LezOp::UseNetwork { reference: "devnet".into() };
    let Ok(LezCall::UseNetwork(r)) = build_lez_call(op) else { panic!("use_network") };
    assert_eq!(r.reference.as_str(), "devnet");
    assert!(matches!(build_lez_call(LezOp::WalletStatus), Ok(LezCall::WalletStatus(_))));
    assert!(matches!(build_lez_call(LezOp::GetFeeState), Ok(LezCall::GetFeeState(_))));

    // Outside the contract: not sent.
    let op = LezOp::CheckRegistry { config_account_id: "x".repeat(129) };
    assert!(build_lez_call(op).is_err());
}

#[test]
fn lezs_failures_are_the_siblings_texts() {
    use lez_t::FailureCode as Code;
    let of = |code, detail: &str| {
        let detail = BoundedText::new(detail).ok();
        lez_reply_failure(&lez_t::Failure { code, detail }).expect("a reply")
    };
    for code in [Code::Failed, Code::TooLarge, Code::Stopping] {
        assert_eq!(of(code, "why"), "");
    }
    for (code, name) in [
        (Code::InvalidCommitment, "invalid_commitment"),
        (Code::InvalidRateLimit, "invalid_rate_limit"),
        (Code::RegistryFull, "registry_full"),
        (Code::TreeFull, "tree_full"),
        (Code::InsufficientBalance, "insufficient_balance"),
    ] {
        assert_eq!(of(code, "needs 5"), format!(r#"{{"error":"{name}: needs 5"}}"#));
    }
    assert_eq!(of(Code::TreeFull, ""), r#"{"error":"tree_full"}"#);
    // An invocation's own failure is an error, not a reply.
    let e = lez_reply_err(&Failure::new(ErrorCode::Timeout, "70000 ms")).unwrap_err();
    assert!(e.contains("70000 ms"), "{e}");
}

// -- the configuration (G542, G553) -------------------------------------------------------------

fn registry(id: &str, epoch: Option<u32>, gap: Option<u32>) -> ConfigRegistry {
    ConfigRegistry {
        epoch_size_sec: epoch,
        max_epoch_gap: gap,
        registry_id: BoundedText::new(id).unwrap(),
    }
}

fn configuration() -> Configuration {
    Configuration {
        epoch_size_sec: 10,
        log: None,
        max_epoch_gap: None,
        provision: false,
        rate_limit: None,
        registries: None,
    }
}

#[test]
fn the_configuration_is_the_crates_start_configuration() {
    let start = |c: &Configuration| -> Value {
        serde_json::from_str(&settings_of(c).expect("settings").start_config).unwrap()
    };
    // `provision` is passed even when false: the crate's default is true, and registers.
    assert_eq!(
        start(&configuration()),
        json!({ "epoch_size_sec": 10, "provision": false, "registries": [] })
    );
    let (a, b) = (format!("logos:devnet:{}", "ab".repeat(32)), "logos:testnet:cd");
    let c = Configuration {
        provision: true,
        max_epoch_gap: Some(2),
        rate_limit: Some(5),
        registries: Some(vec![registry(&a, None, None), registry(b, Some(20), Some(3))]),
        ..configuration()
    };
    assert_eq!(
        start(&c),
        json!({
            "epoch_size_sec": 10, "provision": true, "max_epoch_gap": 2, "rate_limit": 5,
            "registries": [
                { "registry_id": a },
                { "registry_id": b, "epoch_size_sec": 20, "max_epoch_gap": 3 },
            ],
        })
    );
    assert!(settings_of(&configuration()).ok().unwrap().log_level == LogLevel::Warn);
}

#[test]
fn a_zero_the_crate_would_read_as_unset_and_a_blank_registry_are_refused() {
    let with = |r| Configuration { registries: Some(vec![r]), ..configuration() };
    for c in [
        Configuration { epoch_size_sec: 0, ..configuration() },
        Configuration { max_epoch_gap: Some(0), ..configuration() },
        Configuration { rate_limit: Some(0), ..configuration() },
        with(registry(" ", None, None)),
        with(registry("x", Some(0), None)),
        with(registry("x", None, Some(0))),
    ] {
        assert!(settings_of(&c).is_err(), "{c:?}");
    }
}

#[test]
fn every_log_level_maps_to_its_own() {
    for arm in [
        ConfigLogLevel::Arm0,
        ConfigLogLevel::Arm1,
        ConfigLogLevel::Arm2,
        ConfigLogLevel::Arm3,
        ConfigLogLevel::Arm4,
        ConfigLogLevel::Arm5,
        ConfigLogLevel::Arm6,
        ConfigLogLevel::Arm7,
    ] {
        assert_eq!(map_log_level(&arm).as_str(), name(&arm));
    }
}

#[test]
fn a_started_crate_lists_every_configured_registry() {
    let acc = "ab".repeat(32);
    let listed = format!("logos:devnet:{acc}");
    assert_eq!(registry_canonical(&listed), listed);
    let upper = acc.to_ascii_uppercase();
    assert_eq!(registry_canonical(&format!("  logos:DevNet:0x{upper} ")), listed);
    assert_eq!(registry_canonical(&format!("logos:devnet:0X{acc}")), listed);
    assert_eq!(registry_canonical("eip155:59144:0xB9cd"), "eip155:59144:0xB9cd");
    assert_eq!(registry_canonical("not a registry"), "not a registry");

    let spelled = format!("logos:DevNet:0x{upper}");
    let c =
        Configuration { registries: Some(vec![registry(&spelled, None, None)]), ..configuration() };
    let started =
        |registries: &[&str]| result_reply(Ok(json!({ "registries": registries }))).to_string();
    assert_eq!(check_started(&started(&[&listed]), &c), Ok(()));
    assert!(check_started(&started(&[]), &c).unwrap_err().contains(&spelled));
    assert!(check_started(&result_reply(Err("no".into())).to_string(), &c).is_err());
    for text in ["", "[]", "{}", "not json"] {
        assert!(check_started(text, &configuration()).is_err(), "{text}");
    }
}

/// The crate's switch is read as present, empty or not (G553).
#[test]
fn the_crates_environment_switch_is_seen() {
    let _serial = crate::lock(&crate::TEST_GLOBAL_LOCK);
    const SWITCH: &str = "LOGOS_RLN_DISABLE_AUTO_UNLOCK";
    let was = std::env::var_os(SWITCH);
    std::env::remove_var(SWITCH);
    assert_eq!(crate_environment_set(), None);
    std::env::set_var(SWITCH, "");
    assert_eq!(crate_environment_set(), Some(SWITCH));
    match was {
        Some(v) => std::env::set_var(SWITCH, v),
        None => std::env::remove_var(SWITCH),
    }
}
