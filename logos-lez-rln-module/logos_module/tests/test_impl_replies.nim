## lez_rln_module's implementation suite: the crate's replies read as the contract's typed
## results (src/module/replies.nim; plan §3.4, G540, G541, Fable's four conditions) [IMPL].

import std/[json, strutils, unicode]
import unittest2
import pkg/results
import ../src/module/replies

proc lit(text: string): Reply =
  ## A `tstr` method's reply: one JSON string literal holding the crate's text.
  Reply(status: rsReply, text: $(%text))

proc kindOf(a: Answer): FailureKind =
  doAssert a.isErr
  a.error.kind

suite "lez_rln_module replies (plan §3.4) [IMPL]":
  test "a value is the crate's text, unchanged":
    let text = """{"depth":20,"valid_roots":["00"]}"""
    let a = answerOf("get_valid_roots", lit(text))
    check a.isOk and a.get == text

  test "get_merkle_proofs's value is an array":
    let a = answerOf("get_merkle_proofs", lit("[]"))
    check a.isOk and a.get == "[]"

  test "condition 3: the crate's empty text is failed, with no detail":
    let a = answerOf("get_native_balance", lit(""))
    check a.kindOf == fkFailed and a.error.detail == ""

  test "condition 1: a text past its method's bound is too-large; at the bound it is a value":
    let at = "[" & repeat("0,", 2046) & "0]" # 4095 bytes
    let atBound = "[" & repeat("0,", 2047) & "0]" # 4097 bytes
    check at.len == 4095 and atBound.len == 4097
    check answerOf("get_native_balance", lit(at)).isOk
    let a = answerOf("get_native_balance", lit(atBound))
    check a.kindOf == fkTooLarge and a.error.detail == "4097 bytes"
    let bound = "[" & repeat("0,", 2047) & "]"
      # 4096 bytes, not JSON: failed, not too-large
    check bound.len == 4096
    check answerOf("get_native_balance", lit(bound)).kindOf == fkFailed

  test "every method has its CDDL bound, and an unknown method none":
    for (name, bound) in Bounds:
      check boundOf(name) == bound
    check Bounds.len == 10
    check boundOf("start") == 0
    check answerOf("start", lit("{}")).kindOf == fkTooLarge

  test "condition 4: a value is one JSON object or array":
    check answerOf("wallet_status", lit("not json")).kindOf == fkFailed
    check answerOf("wallet_status", lit("\"a string\"")).kindOf == fkFailed
    check answerOf("wallet_status", lit("7")).kindOf == fkFailed
    check answerOf("wallet_status", lit("{} {}")).kindOf == fkFailed
    check answerOf("wallet_status", lit("[1,]")).kindOf == fkFailed
    check answerOf("wallet_status", lit("{\"a\":1,}")).kindOf == fkFailed
    check answerOf("wallet_status", lit("[1] // c")).kindOf == fkFailed
    check answerOf(
      "wallet_status", lit(" {\"a\": [1, -0.5e3, \"\\u00e9\", true, null]} ")
    ).isOk

  test "the strict check is RFC 8259's grammar":
    for good in [
      "{}", "[]", "0", "-0", "1.5", "1e9", "1E-2", "\"x\"", "\"\\n\\/\"", "true",
      "null", " [ {} , [ ] ] ", "{\"a\":{\"b\":[\"c\"]}}",
    ]:
      checkpoint good
      check strictDocument(good)
    for bad in [
      "", " ", "01", "1.", ".5", "+1", "1e", "--1", "[1,]", "{,}", "{\"a\"}",
      "{\"a\":}", "{a:1}", "'x'", "\"\\x\"", "\"\\u12\"", "\"a\tb\"", "[1 2]", "tru",
      "nul", "[", "{\"a\":1", "[1]]", "/* c */ 1",
    ]:
      checkpoint bad
      check not strictDocument(bad)
    check strictDocument(repeat("[", 512) & repeat("]", 512))
    check not strictDocument(repeat("[", 514) & repeat("]", 514))

  test "condition 3: register_member's refusal is the code of its kind, the reason its detail":
    for (kind, fk) in [
      ("invalid_commitment", fkInvalidCommitment),
      ("invalid_rate_limit", fkInvalidRateLimit),
      ("registry_full", fkRegistryFull),
      ("tree_full", fkTreeFull),
      ("insufficient_balance", fkInsufficientBalance),
    ]:
      let a = answerOf("register_member", lit($(%*{"error": kind & ": the reason"})))
      check a.kindOf == fk and a.error.detail == "the reason"
    let unknown = answerOf("register_member", lit("""{"error":"novel: x"}"""))
    check unknown.kindOf == fkFailed and unknown.error.detail == "novel: x"

  test "only register_member's refusals are read; an error object elsewhere is a value":
    let text = """{"error":"registry_full: x"}"""
    check answerOf("check_registry", lit(text)).get == text
    # An object with more keys than `error` is register_member's value.
    let more = """{"error":"registry_full: x","leaf_index":3}"""
    check answerOf("register_member", lit(more)).get == more

  test "the SDK's rejection object is failed, with its message":
    let r = Reply(
      status: rsReply,
      text:
        """{"code":"INVALID_PARAMS","message":"expected 1 argument","origin":"sdk"}""",
    )
    let a = answerOf("get_valid_roots", r)
    check a.kindOf == fkFailed and a.error.detail == "expected 1 argument"

  test "an unknown method and a reply the scaffold could not carry":
    check answerOf("x", Reply(status: rsUnknownMethod)).kindOf == fkFailed
    check answerOf("wallet_status", Reply(status: rsTooLong)).kindOf == fkTooLarge
    check answerOf("wallet_status", Reply(status: rsReply, text: "")).kindOf == fkFailed

  test "a detail is cut to 256 bytes at a UTF-8 boundary":
    check clip("short") == "short"
    let long = repeat("é", 200) # 400 bytes
    let c = clip(long)
    check c.len <= 256 and c.endsWith("...") and c.validateUtf8 == -1
    check refusal(fkFailed, long).detail == c

  test "argsJson is the dispatch's argument array":
    check argsJson([%"a", %3]) == """["a",3]"""
    check argsJson([]) == "[]"

  test "sentOf: what a register_member reply says was sent (G653)":
    # Submitted: the crate's `pending` reply, and its in-flight placeholder.
    check sentOf(lit("""{"leaf_index":4,"tx_result":"ab","pending":true}""")) == snSent
    check sentOf(lit("""{"leaf_index":4,"pending":true}""")) == snSent
    # Nothing sent: a refusal, already_registered, the crate's empty text, the SDK's
    # rejection, no such method.
    check sentOf(lit("""{"error":"insufficient_balance: 3 < 5"}""")) == snNothing
    check sentOf(lit("""{"error":"something new"}""")) == snNothing
    check sentOf(lit("""{"leaf_index":4,"already_registered":true}""")) == snNothing
    check sentOf(lit("")) == snNothing
    check sentOf(Reply(status: rsReply, text: """{"code":-32602,"message":"x"}""")) ==
      snNothing
    check sentOf(Reply(status: rsUnknownMethod)) == snNothing
    # Anything else is read as sent.
    check sentOf(Reply(status: rsTooLong)) == snUnknown
    check sentOf(Reply(status: rsReply, text: "not json")) == snUnknown
    check sentOf(lit("""{"leaf_index":4,"pending":false}""")) == snUnknown
    check sentOf(lit("""{"leaf_index":4}""")) == snUnknown
    check sentOf(lit("[]")) == snUnknown
    check sentOf(lit("{")) == snUnknown
