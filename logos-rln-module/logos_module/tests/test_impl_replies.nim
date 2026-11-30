## rln_module's implementation suite: its pure translations (plan §8; G539-G542) [IMPL].
## - replies.nim: the crate's two dialects read as the contract's typed results (Q3 (a)'s four
##   conditions);
## - lezwire.nim: the crate's outbound calls as lez_rln_module's typed requests, and lez's typed
##   responses as the text the crate's client takes;
## - settings.nim: the typed configuration as the crate's `start` configuration.
## Nothing here runs the crate.

import ./support/keychainguard

requireBuildUser()

import std/[json, os, strutils]
from std/unicode import validateUtf8
import unittest2
import pkg/results
import logos_sdk_common/abi/cstatus
import logos_sdk_common/iface/outcome
import ../generated/[lez_rln_module_types, rln_module_configuration_types]
import ../src/module/[replies, lezwire, settings]

proc tstr(inner: string): Reply =
  ## A `tstr` method's reply, as the generator writes it: one JSON string literal.
  Reply(status: rsReply, text: $(%inner))

proc envelope(value: JsonNode): Reply =
  Reply(status: rsReply, text: $(%*{"error": nil, "success": true, "value": value}))

proc failedEnvelope(error: JsonNode): Reply =
  Reply(status: rsReply, text: $(%*{"error": $error, "success": false, "value": nil}))

proc typedErr(class, kind: string, message = "m"): JsonNode =
  %*{"class": class, "kind": kind, "message": message}

suite "replies: the tstr dialect (G540, Q3 (a)) [IMPL]":
  test "a value is the crate's text, unchanged":
    let a = answerOf("lock_keystore", tstr("""{"locked":true}"""))
    check a.isOk and a.get == """{"locked":true}"""

  test "condition 2: the in-band error is a typed failure, never a value":
    let a = answerOf(
      "get_membership_state",
      tstr($(%*{"error": typedErr("permanent", "invalid_argument", "bad id")})),
    )
    check a.isErr
    check a.error.class == fcPermanent and a.error.kind == fkInvalidArgument
    check a.error.message == "bad id"

  test "condition 3: every crate kind keeps its class and kind":
    for k in FailureKind:
      if k in {fkStopping, fkTooLarge, fkMalformedReply}:
        continue
      for c in FailureClass:
        let a = answerOf(
          "lock_keystore", tstr($(%*{"error": typedErr($c, $k)}))
        )
        checkpoint $c & " " & $k
        check a.isErr and a.error.class == c and a.error.kind == k

  test "the module's own kinds, or an unknown class or kind, in the crate's error are malformed":
    for e in [
      typedErr("permanent", "too_large"),
      typedErr("permanent", "stopping"),
      typedErr("permanent", "malformed_reply"),
      typedErr("fatal", "internal"),
      typedErr("permanent", "brand_new"),
      %*{"kind": "internal"},
      %"internal",
    ]:
      let a = answerOf("lock_keystore", tstr($(%*{"error": e})))
      checkpoint $e
      check a.isErr and a.error.kind == fkMalformedReply

  test "condition 1: a value past its method's bound is too_large":
    let big = $(%*{"pad": repeat("x", 4100)})
    let a = answerOf("lock_keystore", tstr(big))
    check a.isErr and a.error.kind == fkTooLarge and a.error.class == fcPermanent
    check a.error.message == $big.len & " bytes"
    check answerOf("get_memberships", tstr(big)).isOk # its bound is 1 MiB

  test "condition 4: a value that is not one strict JSON object is malformed":
    for inner in [
      "", "[]", "\"text\"", "{} {}", "{\"a\":1,}", "{\"a\":01}", "{\"a\":NaN}",
      "{\"a\":\"\x01\"}",
    ]:
      let a = answerOf("lock_keystore", tstr(inner))
      checkpoint inner
      check a.isErr and a.error.kind == fkMalformedReply
    check answerOf("lock_keystore", Reply(status: rsReply, text: "not json")).error.kind ==
      fkMalformedReply

  test "the SDK's rejection object is invalid_argument with its message":
    let a = answerOf(
      "get_memberships",
      Reply(
        status: rsReply,
        text: $(%*{"code": "invalid_args", "message": "expected 1 argument", "origin": "sdk"}),
      ),
    )
    check a.isErr and a.error.kind == fkInvalidArgument
    check a.error.message == "expected 1 argument"

  test "an unknown method, a reply too long to carry, a method outside the contract":
    check answerOf("lock_keystore", Reply(status: rsUnknownMethod)).error.kind == fkInternal
    check answerOf("lock_keystore", Reply(status: rsTooLong)).error.kind == fkTooLarge
    for m in ["start", "stop", "provision_wallet_home", "nope"]:
      check answerOf(m, tstr("{}")).error.kind == fkInternal

  test "a message is cut to 1024 bytes at a UTF-8 boundary":
    let long = repeat("é", 600) # 1200 bytes
    let a = answerOf(
      "lock_keystore", tstr($(%*{"error": typedErr("permanent", "internal", long)}))
    )
    check a.error.message.len <= MaxMessage
    check a.error.message.endsWith("...")
    check validateUtf8(a.error.message) == -1

suite "replies: the result dialect (G541, Q3 (a)) [IMPL]":
  test "a value is the whole success envelope, as the generator wrote it":
    let r = envelope(%*{"epoch_index": 7, "rate_limit": 1, "remaining": 1})
    let a = answerOf("get_epoch_quota", r)
    check a.isOk and a.get == r.text
    check a.get.startsWith("""{"error":null,"success":true,"value":""")

  test "success:false is the typed failure the error text carries":
    let a = answerOf(
      "validate_proof", failedEnvelope(typedErr("not_ready", "not_ready", "cold window"))
    )
    check a.isErr and a.error.class == fcNotReady and a.error.kind == fkNotReady
    check a.error.message == "cold window"

  test "an envelope off its shape is malformed":
    for text in [
      """{"error":null,"success":true}""",
      """{"error":null,"success":true,"value":{},"extra":1}""",
      """{"error":"x","success":true,"value":{}}""",
      """{"error":null,"success":"yes","value":{}}""",
      """{"error":null,"success":true,"value":[1]}""",
      """{"error":null,"success":false,"value":null}""",
      """{"error":"not json","success":false,"value":null}""",
      """{"error":"{\"kind\":\"internal\"}","success":false,"value":null}""",
      "\"a string\"",
    ]:
      let a = answerOf("get_epoch_quota", Reply(status: rsReply, text: text))
      checkpoint text
      check a.isErr and a.error.kind == fkMalformedReply

  test "condition 1 holds for an envelope too":
    let r = envelope(%*{"pad": repeat("x", 4100)})
    check answerOf("get_registry_parameters", r).error.kind == fkTooLarge

  test "the SDK's rejection object is invalid_argument":
    let a = answerOf(
      "validate_proof",
      Reply(
        status: rsReply,
        text: $(%*{"code": "invalid_args", "message": "m", "origin": "sdk"}),
      ),
    )
    check a.isErr and a.error.kind == fkInvalidArgument

  test "argsJson is the dispatch's positional array":
    check argsJson([%"a", %3, %""]) == """["a",3,""]"""
    check argsJson([]) == "[]"

suite "lezwire: the crate's outbound calls (G539) [IMPL]":
  test "each of lez_rln_module's ten methods, positionally":
    let r = decodeCall("register_member", """["cfg","","ab",5]""")
    check r.isOk and r.get.kind == lcRegisterMember
    check r.get.registerMember.config_account_id == "cfg"
    check r.get.registerMember.payer_account_id == ""
    check r.get.registerMember.id_commitment_hex == "ab"
    check r.get.registerMember.rate_limit == 5
    check decodeCall("get_merkle_proofs", """["cfg","[1,2]"]""").get.getMerkleProofs.leaf_indices_json ==
      "[1,2]"
    check decodeCall("get_valid_roots", """["acc"]""").get.getValidRoots.rln_account_id_hex ==
      "acc"
    check decodeCall("get_native_balance", """[""]""").get.getNativeBalance.account_id == ""
    check decodeCall("get_membership", """["cfg","c"]""").get.getMembership.id_commitment_hex ==
      "c"
    check decodeCall("get_registry_bounds", """["cfg"]""").get.kind == lcGetRegistryBounds
    check decodeCall("wallet_status", "[]").get.kind == lcWalletStatus
    check decodeCall("use_network", """["devnet"]""").get.useNetwork.reference == "devnet"
    check decodeCall("get_fee_state", "[]").get.kind == lcGetFeeState
    check decodeCall("check_registry", """["cfg"]""").get.kind == lcCheckRegistry

  test "an unknown method, a wrong arity or type, arguments that are not an array, are refused":
    for (m, a) in [
      ("start", "[]"),
      ("request", """["x"]"""),
      ("wallet_status", """["x"]"""),
      ("get_valid_roots", "[]"),
      ("get_valid_roots", "[7]"),
      ("register_member", """["cfg","","ab","5"]"""),
      ("register_member", """["cfg","","ab"]"""),
      ("wallet_status", "{}"),
      ("wallet_status", "not json"),
    ]:
      checkpoint m & " " & a
      check decodeCall(m, a).isErr

  test "a value goes back as one JSON string literal of lez's text":
    let r = shimReplyOf(
      Result[LezRlnWalletStatusResponse, InvocationFailure].ok(
        LezRlnWalletStatusResponse(
          kind: LezRlnWalletStatusResponseKind.Map_value,
          arm_Map_value: LezRlnWalletStatusResponseARMapValueMap(value: """{"ready":true}"""),
        )
      )
    )
    check r.ok == ReplyOk
    check parseJson(r.text).getStr == """{"ready":true}"""

  proc failed(code: LezRlnFailureCodeKind, detail = ""): ShimReply =
    shimReplyOf(
      Result[LezRlnRegisterMemberResponse, InvocationFailure].ok(
        LezRlnRegisterMemberResponse(
          kind: LezRlnRegisterMemberResponseKind.Map_failure,
          arm_Map_failure: LezRlnRegisterMemberResponseARMapFailureMap(
            failure: LezRlnFailure(
              code: LezRlnFailureCode(kind: code),
              detail: (if detail.len == 0: Opt.none(string) else: Opt.some(detail)),
            )
          ),
        )
      )
    )

  test "failed, too-large and stopping are the sibling's empty text":
    for k in [
      LezRlnFailureCodeKind.Failed, LezRlnFailureCodeKind.Too_large,
      LezRlnFailureCodeKind.Stopping,
    ]:
      let r = failed(k, "why")
      checkpoint $k
      check r.ok == ReplyOk and parseJson(r.text).getStr == ""

  test "register_member's five refusals are the sibling's refusal object again":
    for (k, name) in [
      (LezRlnFailureCodeKind.Invalid_commitment, "invalid_commitment"),
      (LezRlnFailureCodeKind.Invalid_rate_limit, "invalid_rate_limit"),
      (LezRlnFailureCodeKind.Registry_full, "registry_full"),
      (LezRlnFailureCodeKind.Tree_full, "tree_full"),
      (LezRlnFailureCodeKind.Insufficient_balance, "insufficient_balance"),
    ]:
      let r = failed(k, "needs 5")
      let inner = parseJson(parseJson(r.text).getStr)
      checkpoint name
      check r.ok == ReplyOk and inner == %*{"error": name & ": needs 5"}
    let bare = parseJson(parseJson(failed(LezRlnFailureCodeKind.Tree_full).text).getStr)
    check bare == %*{"error": "tree_full"}

  test "an invocation's own failure is an error reply; no route is the SDK's no-client text":
    let r = shimReplyOf(
      Result[LezRlnWalletStatusResponse, InvocationFailure].err(
        failure(ecTimeout, "70000 ms")
      )
    )
    check r.ok == ReplyError and "70000 ms" in r.text
    let n = noClient("the route is not ready")
    check n.ok == ReplyNoClient
    check n.text.startsWith("Failed to create protocol client for liblogos_lez_rln_module")

suite "settings: the crate's start configuration (G542) [IMPL]":
  test "the typed configuration as the crate's, registries as objects":
    let s = settingsOf(
      RlnConfiguration(
        epoch_size_sec: 10,
        provision: true,
        max_epoch_gap: Opt.some(2'u32),
        rate_limit: Opt.some(5'u32),
        registries: Opt.some(
          @[
            RlnConfigRegistry(registry_id: "logos:devnet:" & repeat("ab", 32)),
            RlnConfigRegistry(
              registry_id: "logos:testnet:" & repeat("cd", 32),
              epoch_size_sec: Opt.some(20'u32),
              max_epoch_gap: Opt.some(3'u32),
            ),
          ]
        ),
      )
    )
    check s.isOk
    check s.get.provision
    check s.get.logLevel == DefaultLogLevel
    check parseJson(s.get.startConfig) ==
      %*{
        "epoch_size_sec": 10,
        "provision": true,
        "max_epoch_gap": 2,
        "rate_limit": 5,
        "registries": [
          {"registry_id": "logos:devnet:" & repeat("ab", 32)},
          {
            "registry_id": "logos:testnet:" & repeat("cd", 32),
            "epoch_size_sec": 20,
            "max_epoch_gap": 3,
          },
        ],
      }

  test "provision false is passed, never left to the crate's default of true":
    let s = settingsOf(RlnConfiguration(epoch_size_sec: 1, provision: false)).get
    let doc = parseJson(s.startConfig)
    check doc["provision"].getBool == false
    check doc["registries"] == %*[]

  test "a zero the crate would read as unset, and a blank registry id, are refused":
    var c = RlnConfiguration(epoch_size_sec: 0, provision: false)
    check settingsOf(c).isErr
    c.epoch_size_sec = 1
    c.max_epoch_gap = Opt.some(0'u32)
    check settingsOf(c).isErr
    c.max_epoch_gap = Opt.none(uint32)
    c.rate_limit = Opt.some(0'u32)
    check settingsOf(c).isErr
    c.rate_limit = Opt.none(uint32)
    c.registries = Opt.some(@[RlnConfigRegistry(registry_id: " ")])
    check settingsOf(c).isErr
    c.registries =
      Opt.some(@[RlnConfigRegistry(registry_id: "x", max_epoch_gap: Opt.some(0'u32))])
    check settingsOf(c).isErr

  test "the log level":
    let c = RlnConfiguration(
      epoch_size_sec: 1,
      provision: false,
      log: Opt.some(
        RlnConfigLog(level: Opt.some(RlnConfigLogLevel(kind: RlnConfigLogLevelKind.Debug)))
      ),
    )
    check settingsOf(c).get.logLevel == llDebug

  test "registryCanonical is the form the crate lists (registry_id.rs parse)":
    let acc = repeat("ab", 32)
    check registryCanonical("logos:devnet:" & acc) == "logos:devnet:" & acc
    check registryCanonical("  logos:DevNet:0x" & acc.toUpperAscii & " ") ==
      "logos:devnet:" & acc
    check registryCanonical("logos:devnet:0X" & acc) == "logos:devnet:" & acc
    check registryCanonical("eip155:59144:0xB9cd") == "eip155:59144:0xB9cd"
    check registryCanonical("not a registry") == "not a registry"

  test "the crate's environment switch is read as present, empty or not":
    delEnv("LOGOS_RLN_DISABLE_AUTO_UNLOCK")
    check crateEnvironmentSet().isNone
    putEnv("LOGOS_RLN_DISABLE_AUTO_UNLOCK", "")
    check crateEnvironmentSet() == Opt.some("LOGOS_RLN_DISABLE_AUTO_UNLOCK")
    delEnv("LOGOS_RLN_DISABLE_AUTO_UNLOCK")
