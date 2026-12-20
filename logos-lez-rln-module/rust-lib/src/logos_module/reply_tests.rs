//! The crate's replies read as the contract's typed results (DECISIONS G540, G541, G653).

use super::*;
use serde_json::{json, Value};
use t::FailureCode as Code;

/// The crate's text as a method's reply.
fn lit(text: &str) -> Option<Value> {
    Some(Value::from(text))
}

fn refused(meth: &str, text: &str) -> Refusal {
    answer_of(meth, lit(text)).expect_err(text)
}

/// The crate's `pending` reply around the wallet's result, as text or as an object.
fn pending_around(result: &Value, as_text: bool) -> String {
    let carried = if as_text { Value::from(result.to_string()) } else { result.clone() };
    json!({ "leaf_index": 4, "tx_result": carried, "pending": true }).to_string()
}

#[test]
fn a_value_is_the_crates_text_unchanged() {
    let text = r#" {"valid_roots": ["00"], "depth":20} "#;
    assert_eq!(answer_of("get_valid_roots", lit(text)).unwrap(), text);
    assert_eq!(answer_of("get_merkle_proofs", lit("[]")).unwrap(), "[]");
}

#[test]
fn condition_1_a_text_past_its_methods_bound_is_too_large() {
    let at = format!("[{}0]", "0,".repeat(2046));
    let past = format!("[{}0]", "0,".repeat(2047));
    assert_eq!((at.len(), past.len()), (4095, 4097));
    assert!(answer_of("get_native_balance", lit(&at)).is_ok());
    let r = refused("get_native_balance", &past);
    assert_eq!(r.code, Code::TooLarge);
    assert_eq!(r.detail.as_deref(), Some("4097 bytes"));
    // At the bound and not JSON: `failed`, not `too-large`.
    let broken = format!("[{}]", "0,".repeat(2047));
    assert_eq!(broken.len(), 4096);
    assert_eq!(refused("get_native_balance", &broken).code, Code::Failed);
}

/// The contract's bounds. The response types carry them too, so a reply inside its bound always
/// fits its response (`map_resp!`).
#[test]
fn every_method_has_its_bound_and_another_name_none() {
    for (meth, bound) in [
        ("get_valid_roots", 65_536),
        ("get_merkle_proofs", 4_194_304),
        ("register_member", 16_384),
        ("get_native_balance", 4_096),
        ("get_membership", 4_096),
        ("get_registry_bounds", 4_096),
        ("wallet_status", 8_192),
        ("use_network", 8_192),
        ("get_fee_state", 16_384),
        ("check_registry", 8_192),
    ] {
        assert_eq!(bound_of(meth), bound, "{meth}");
    }
    assert_eq!(bound_of("start"), 0);
    assert_eq!(refused("start", "{}").code, Code::TooLarge);
}

#[test]
fn condition_3_the_crates_empty_text_is_failed_with_no_detail() {
    let r = refused("get_native_balance", "");
    assert_eq!((r.code, r.detail), (Code::Failed, None));
}

#[test]
fn condition_3_a_refusal_of_register_member_is_the_code_of_its_kind() {
    for (kind, code) in [
        ("invalid_commitment", Code::InvalidCommitment),
        ("invalid_rate_limit", Code::InvalidRateLimit),
        ("registry_full", Code::RegistryFull),
        ("tree_full", Code::TreeFull),
        ("insufficient_balance", Code::InsufficientBalance),
    ] {
        let text = json!({ "error": format!("{kind}: the reason") }).to_string();
        let r = refused("register_member", &text);
        assert_eq!((r.code, r.detail.as_deref()), (code, Some("the reason")));
    }
    let r = refused("register_member", r#"{"error":"novel: x"}"#);
    assert_eq!((r.code, r.detail.as_deref()), (Code::Failed, Some("novel: x")));
}

/// [LR-C3] Under frozen contract `06b28059...`, v6.3.2's `unauthorized_payer` refusal maps to
/// `Code::Failed` carrying the full text in `detail`, and `sent_of` classifies it as
/// `Sent::Nothing` (immediately releasing `PayerQueue`).
#[test]
fn unauthorized_payer_maps_to_failed_and_releases_payer_queue() {
    let text = r#"{"error":"unauthorized_payer: register_member only pays from the module's own payer"}"#;
    let r = refused("register_member", text);
    assert_eq!(
        (r.code, r.detail.as_deref()),
        (
            Code::Failed,
            Some("unauthorized_payer: register_member only pays from the module's own payer"),
        )
    );
    assert!(sent_of(&lit(text)) == Sent::Nothing);
}

#[test]
fn only_a_lone_error_of_register_member_is_a_refusal() {
    let text = r#"{"error":"registry_full: x"}"#;
    assert_eq!(answer_of("check_registry", lit(text)).unwrap(), text);
    let more = r#"{"error":"registry_full: x","leaf_index":3}"#;
    assert_eq!(answer_of("register_member", lit(more)).unwrap(), more);
}

#[test]
fn condition_4_a_value_is_one_json_object_or_array() {
    for bad in [
        "not json",
        "\"text\"",
        "7",
        "true",
        "null",
        "{} {}",
        "[1,]",
        "{\"a\":1,}",
        "[1] // c",
        "/* c */ {}",
        "{a:1}",
        "{'a':1}",
        "{\"a\":01}",
        "{\"a\":1.}",
        "{\"a\":+1}",
        "{\"a\":NaN}",
        "[\"a\tb\"]",
        "[\"\\x\"]",
        "[\"\\u12\"]",
        "[1 2]",
        "[",
        "[1]]",
        " ",
    ] {
        assert_eq!(refused("wallet_status", bad).code, Code::Failed, "{bad}");
    }
    let good = r#" {"a": [1, -0.5e3, "\u00e9", true, null]} "#;
    assert_eq!(answer_of("wallet_status", lit(good)).unwrap(), good);
}

#[test]
fn a_rejection_object_no_method_and_another_shape_are_failed() {
    let rejection = json!({ "code": "INVALID_PARAMS", "message": "expected 1", "origin": "sdk" });
    let r = answer_of("get_valid_roots", Some(rejection)).unwrap_err();
    assert_eq!((r.code, r.detail.as_deref()), (Code::Failed, Some("expected 1")));
    assert_eq!(answer_of("wallet_status", None).unwrap_err().code, Code::Failed);
    assert_eq!(answer_of("wallet_status", Some(json!(7))).unwrap_err().code, Code::Failed);
}

#[test]
fn a_detail_is_cut_to_256_bytes_at_a_character_boundary() {
    assert_eq!(clip("short", MAX_DETAIL), "short");
    let long = "é".repeat(200);
    let r = refusal(Code::Failed, Some(long));
    let cut = r.detail.clone().unwrap();
    assert_eq!(cut, format!("{}...", "é".repeat(126)));
    // What the contract carries is the same text.
    assert_eq!(to_lez_failure(r).detail.unwrap().as_str(), cut);
    assert_eq!(refusal(Code::Failed, Some(String::new())).detail, None);
}

/// [G653] What a `register_member` reply says was sent.
#[test]
fn sent_of_reads_what_was_sent() {
    let is = |raw: Option<Value>, want: Sent| assert!(sent_of(&raw) == want, "{raw:?}");
    // The crate's `pending` reply, and its in-flight placeholder.
    is(lit(r#"{"leaf_index":4,"tx_result":"ab","pending":true}"#), Sent::Registration);
    is(lit(r#"{"leaf_index":4,"pending":true}"#), Sent::Registration);
    // A refusal, already_registered, the empty text, the SDK's rejection, no such method.
    is(lit(r#"{"error":"insufficient_balance: 3 < 5"}"#), Sent::Nothing);
    is(lit(r#"{"error":"something new"}"#), Sent::Nothing);
    is(lit(r#"{"leaf_index":4,"already_registered":true}"#), Sent::Nothing);
    is(lit(""), Sent::Nothing);
    is(Some(json!({ "code": -32602, "message": "x" })), Sent::Nothing);
    is(None, Sent::Nothing);
    // Anything else is held as sent.
    is(Some(json!(7)), Sent::Unknown);
    is(lit("not json"), Sent::Unknown);
    is(lit(r#"{"leaf_index":4,"pending":false}"#), Sent::Unknown);
    is(lit(r#"{"leaf_index":4}"#), Sent::Unknown);
    is(lit("[]"), Sent::Unknown);
    is(lit("{"), Sent::Unknown);
}

/// [G653] The crate answers `pending` around a wallet result whose `success` is false.
#[test]
fn a_send_the_wallet_failed_is_failed_and_still_read_as_sent() {
    let errored = json!({ "error": "wallet_ffi error 7", "success": false, "tx_hash": "" });
    let r = refused("register_member", &pending_around(&errored, true));
    assert_eq!(r.code, Code::Failed);
    assert_eq!(
        r.detail.as_deref(),
        Some(
            "the wallet's send failed (wallet_ffi error 7); it may still land, so confirm with \
             get_membership"
        )
    );
    assert!(sent_of(&lit(&pending_around(&errored, true))) == Sent::Registration);
    assert_eq!(refused("register_member", &pending_around(&errored, false)).code, Code::Failed);

    let hashed = json!({ "error": "", "success": false, "tx_hash": "ab12" });
    let r = refused("register_member", &pending_around(&hashed, true));
    assert!(r.detail.unwrap().contains("(no error given, tx ab12)"));
    let long = json!({ "error": "x".repeat(400), "success": false, "tx_hash": "" });
    let r = refused("register_member", &pending_around(&long, true));
    assert!(r.code == Code::Failed && r.detail.unwrap().len() <= MAX_DETAIL);

    // A sent result, an unreadable one and none are values; so is one that is not pending,
    // and another method's.
    let sent = json!({ "error": "", "success": true, "tx_hash": "ab12" });
    let not_pending = json!({ "tx_result": errored.to_string(), "pending": false }).to_string();
    for text in [
        &pending_around(&sent, true),
        r#"{"leaf_index":4,"tx_result":"ab","pending":true}"#,
        r#"{"leaf_index":4,"pending":true}"#,
        &not_pending,
    ] {
        assert_eq!(answer_of("register_member", lit(text)).unwrap(), *text);
    }
    assert!(answer_of("get_membership", lit(&pending_around(&errored, true))).is_ok());
}
