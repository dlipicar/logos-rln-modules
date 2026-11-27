## rln_module's implementation suite: the scaffold (rust/provider_gen.rs) over the crate, its C
## entry points called directly (plan §8; G539; S5's driver, grown) [IMPL]. The driver is
## tests/support/scaffolddriver.nim: a post function standing in for the kit's `lcn_kit_post`,
## and a script standing in for lez_rln_module, answering with `lcn_shim_reply` as the module's
## route code does. The script is a stub of the chain: no registry and no transaction. The
## chain path is N-5d.7's.
##
## - before the start: the lanes, the reply bytes of both dialects and the SDK's rejection, a
##   call with no transport (the SDK's no-client text) and one the transport refuses, each
##   answered at once;
## - started with `provision: true` and one registry (planning's first item for N-5d.4): the
##   pass waits for the wallet, reads the price, and waits in `awaiting_funding` while the
##   payer holds 0, which `get_membership_state` shows; funding clears it with no restart:
##   `registering`, one `register_member`, `done`; the read-back then posts
##   `membership_state_changed`;
## - the fast lane answers while the general lane is held by a lez read, and a job queued
##   behind it waits;
## - destroy in Fable's order with the lez read outstanding: the shim fails it, the queued job
##   is dropped, nothing is posted after, and a late completion is refused.
##
## `_destroy` while the pass still waits for funding is test_impl_destroy_waiting, a process of
## its own (one start per process).
##
## Loopback only: nothing leaves the process. The funding wait polls every 5 s (ensure.rs TICK)
## and the read-back every 15 s (poller.rs TICK), so the suite takes about a minute.

import ./support/keychainguard

requireBuildUser()

import std/[atomics, json, monotimes, os, posix, strutils, tempfiles, times]
import unittest2
import ./support/scaffolddriver

# Before the start -----------------------------------------------------------------------

proc refusing(
    user: pointer, target, meth, args: cstring, timeoutMs: cint, ticket: uint64
): cint {.cdecl, gcsafe, raises: [].} =
  1

suite "rln_module scaffold, before the start (G539) [IMPL]":
  test "the lanes: validate_proof and get_epoch_quota fast, every other method general":
    check lcnProviderLane("validate_proof") == 1
    check lcnProviderLane("get_epoch_quota") == 1
    for m in [
      "unlock_keystore", "lock_keystore", "unlock_keystore_auto",
      "remember_keystore_password", "register_membership", "get_membership_state",
      "get_memberships", "select_membership", "get_merkle_proof", "get_valid_roots",
      "generate_proof", "get_registry_parameters",
    ]:
      checkpoint m
      check lcnProviderLane(m.cstring) == 0

  test "the reply bytes: a tstr method's reply is one JSON string literal of the crate's JSON":
    let doc = tstrInner(sync("lock_keystore", "[]"))
    check doc.kind == JObject

  test "the reply bytes: a result method's reply is the envelope, its keys in order, its error typed text":
    let r = sync("get_epoch_quota", $(%*[Registry, Scope, $getTime().toUnix]))
    check r.startsWith("""{"error":""")
    let doc = parseJson(r)
    check doc["success"].getBool == false and doc["value"].kind == JNull
    let e = parseJson(doc["error"].getStr)
    check e["class"].getStr == "not_ready" and e["kind"].getStr == "not_ready"

  test "the reply bytes: an unknown method or arguments not an array are null; a wrong arity the SDK's rejection":
    check sync("no_such_method", "[]") == "<null>"
    check sync("lock_keystore", "{}") == "<null>"
    let rej = parseJson(sync("get_memberships", "[]"))
    check rej.kind == JObject and rej.hasKey("code") and rej.hasKey("message")

  test "start, stop and provision_wallet_home are not the contract's":
    for m in ["start", "stop", "provision_wallet_home"]:
      check lcnProviderDispatch(m.cstring, "[]", 1) == -3

  test "F8.4: with no transport, a lez call answers at once (the SDK's no-client text)":
    let t0 = getMonoTime()
    let doc = tstrInner(sync("get_valid_roots", $(%*[Registry])))
    check (getMonoTime() - t0).inMilliseconds < 2_000
    check doc["error"]["kind"].getStr == "provider_failure"

  test "a call the transport refuses answers at once, not never":
    lcnShimSetTransport(refusing, nil)
    let t0 = getMonoTime()
    let doc = tstrInner(sync("get_valid_roots", $(%*[Registry])))
    check (getMonoTime() - t0).inMilliseconds < 2_000
    check doc["error"]["kind"].getStr == "provider_failure"
    lcnShimSetTransport(nil, nil)

# Started --------------------------------------------------------------------------------

suite "rln_module scaffold, started with provision: true (F8.7, G542) [IMPL]":
  let state = createTempDir("rln-scaffold-", "")
  discard posix.chmod(state.cstring, Mode(0o700))
  let config = $(%*{
    "epoch_size_sec": 10,
    "provision": true,
    "rate_limit": RateLimit,
    "registries": [{"registry_id": Registry}],
  })

  proc init(post, poster, reply, event, outbound: pointer, slot: ptr cstring): cint =
    lcnProviderInit(
      "", "", state.cstring, post, poster, reply, event, outbound,
      2, # fast workers
      1, # one general worker: a held call queues the next
      10_000, config.cstring, slot,
    )

  test "a null poster, callback or reply slot is refused":
    var s: cstring
    let p = cast[pointer](testPost)
    let (r, e, o) =
      (cast[pointer](onReply), cast[pointer](onEvent), cast[pointer](onOutbound))
    check init(p, nil, r, e, o, addr s) == 3
    check init(p, addr posterToken, nil, e, o, addr s) == 3
    check init(p, addr posterToken, r, nil, o, addr s) == 3
    check init(p, addr posterToken, r, e, nil, addr s) == 3
    check init(p, addr posterToken, r, e, o, nil) == 3

  test "the start: the crate's envelope lists the registry; no second start in the process":
    var s: cstring
    let p = cast[pointer](testPost)
    let (r, e, o) =
      (cast[pointer](onReply), cast[pointer](onEvent), cast[pointer](onOutbound))
    check init(p, addr posterToken, r, e, o, addr s) == 0
    check not s.isNil
    let doc = parseJson($s)
    lcnProviderStringFree(s)
    check doc["success"].getBool
    check doc["value"]["registries"] == %*[Registry]
    var s2: cstring
    check init(p, addr posterToken, r, e, o, addr s2) == 2

  test "an unfunded payer: the pass waits in awaiting_funding, shown by get_membership_state":
    var step = ""
    var detail = ""
    let reached = pumpUntil(
      40_000,
      proc(): bool =
        let v = provisioning()
        if not v.isNil and v.kind == JObject:
          step = v{"step"}.getStr
          detail = v{"detail"}.getStr
        step == "awaiting_funding" and detail.endsWith("it holds 0"),
    )
    checkpoint step & ": " & detail
    check reached
    check Payer in detail
    check count("wallet_status") >= 1 and count("check_registry") == 1
    check count("get_registry_bounds") >= 1 and count("get_native_balance") >= 1
    check count("register_member") == 0

  test "funding clears it with no restart: registering, one register_member, a membership":
    # Once the membership exists, get_membership_state shows it (its state read back from
    # lez) and no longer the pass's step.
    funded = true
    var steps: seq[string]
    var state = ""
    let done = pumpUntil(
      40_000,
      proc(): bool =
        let r = call("get_membership_state", %*[Registry, Scope])
        let doc = tstrInner(r.text)
        let v = doc{"provisioning"}
        if not v.isNil and v.kind == JObject:
          let s = v{"step"}.getStr
          if steps.len == 0 or steps[^1] != s:
            steps.add s
        state = doc{"state"}.getStr
        state in ["pending", "active"],
    )
    checkpoint $steps & " " & state
    check done
    check steps.len == 0 or steps[^1] in ["awaiting_funding", "registering", "done"]
    check count("register_member") == 1
    let all = tstrInner(call("get_memberships", %*[Registry]).text)
    check all["memberships"].len == 1

  test "a store holding a credential: a wrong password is bad_password, the auto-unlock opens it":
    check tstrInner(call("lock_keystore", %*[]).text) == %*{"locked": true}
    let wrong = tstrInner(call("unlock_keystore", %*["not the password"]).text)
    check wrong{"error"}{"kind"}.getStr == "bad_password"
    let auto = tstrInner(call("unlock_keystore_auto", %*[]).text)
    check auto{"error"}.isNil

  test "the read-back confirms it: membership_state_changed, five strings":
    check pumpUntil(60_000, proc(): bool = events.len > 0)
    if events.len > 0:
      let a = parseJson(events[0].text)
      check a.kind == JArray and a.len == 5
      for x in a:
        check x.kind == JString
      check a[0].getStr == Registry
      check a[3].getStr == "active" and a[4].getStr == "pending"

  test "L14: the fast lane answers while the general lane is held by a lez read":
    inc nextTicket
    let heldCall = nextTicket
    check lcnProviderDispatch("get_valid_roots", cstring($(%*[HeldRegistry])), heldCall) == 0
    check pumpUntil(10_000, proc(): bool = held.len > 0)
    inc nextTicket
    let queued = nextTicket
    check lcnProviderDispatch("get_memberships", cstring($(%*[Registry])), queued) == 0
    let t0 = getMonoTime()
    let q = call("get_epoch_quota", %*[Registry, Scope, $getTime().toUnix], 2_000)
    echo "get_epoch_quota on the fast lane: ", (getMonoTime() - t0).inMilliseconds, " ms"
    check parseJson(q.text)["success"].getBool
    check replyFor(heldCall) < 0 and replyFor(queued) < 0

  test "destroy in Fable's order: the lez read failed, the queued job dropped, nothing posted after":
    pump()
    let before = postCount.load
    let t0 = getMonoTime()
    let left = lcnProviderShutdown(200)
    let took = (getMonoTime() - t0).inMilliseconds
    echo "destroyed in ", took, " ms; lane workers left: ", left
    check took < 1_000
    check lcnProviderDispatch("lock_keystore", "[]", 1) == -1
    # A late completion of the failed lez read is refused, not delivered.
    if held.len > 0:
      lcnShimReply(held[0], 1, cstring($(%answerFor("get_valid_roots", %*[HeldAccount]))))
    sleep(1_500)
    check postCount.load == before

  removeDir(state)
