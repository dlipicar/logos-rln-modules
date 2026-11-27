## rln_module's implementation suite: the scaffold (rust/provider_gen.rs) over the crate, its C
## entry points called directly (plan §8; G539; S5's driver, grown) [IMPL]. The post function
## here stands in for the kit's `lcn_kit_post`: it records each post, and the suite's thread
## reads them. The outbound calls the scaffold posts are answered here, by a script standing in
## for lez_rln_module, with `lcn_shim_reply` as the module's route code answers them.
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
## Loopback only: nothing leaves the process. The funding wait polls every 5 s (ensure.rs TICK)
## and the read-back every 15 s (poller.rs TICK), so the suite takes about a minute.

import ./support/keychainguard

requireBuildUser()

import std/[atomics, json, locks, monotimes, os, posix, strutils, tempfiles, times]
import unittest2

type
  PostCallback = proc(payload: pointer) {.cdecl, gcsafe, raises: [].}
  Head {.bycopy.} = object
    ticket: uint64
    status: uint32
    len: uint32

  PostKind = enum
    pkReply
    pkEvent
    pkOutbound

  Posted = object
    kind: PostKind
    ticket: uint64
    status: uint32
    text: string

  CallFn = proc(
    user: pointer, target, meth, args: cstring, timeoutMs: cint, ticket: uint64
  ): cint {.cdecl, gcsafe, raises: [].}

proc lcnProviderInit(
  modulePath, instanceId, persistencePath: cstring,
  post, poster, replyCallback, eventCallback, outboundCallback: pointer,
  fastWorkers, generalWorkers, readyTimeoutMs: cint,
  startConfigJson: cstring,
  startReply: ptr cstring,
): cint {.importc: "lcn_provider_init", cdecl.}

proc lcnProviderDispatch(
  meth, argsJson: cstring, ticket: uint64
): cint {.importc: "lcn_provider_dispatch", cdecl.}

proc lcnProviderDispatchSync(
  meth, argsJson: cstring
): cstring {.importc: "lcn_provider_dispatch_sync", cdecl.}

proc lcnProviderStringFree(s: cstring) {.importc: "lcn_provider_string_free", cdecl.}
proc lcnProviderLane(meth: cstring): cint {.importc: "lcn_provider_lane", cdecl.}
proc lcnProviderShutdown(waitMs: cint): cint {.importc: "lcn_provider_shutdown", cdecl.}
proc lcnShimReply(ticket: uint64, ok: cint, json: cstring) {.importc: "lcn_shim_reply", cdecl.}
proc lcnShimSetTransport(
  call: CallFn, user: pointer
) {.importc: "lcn_shim_set_transport", cdecl.}
proc cFree(p: pointer) {.importc: "free", header: "<stdlib.h>".}

const
  Account = repeat("ab", 32)
  Registry = "logos:devnet:" & Account
  HeldAccount = repeat("cd", 32)
  HeldRegistry = "logos:devnet:" & HeldAccount
  Scope = repeat("01", 32)
  Payer = repeat("ef", 32)
  Root = repeat("00", 31) & "01"
  RateLimit = 5

# The posts: written on the scaffold's threads, so no Nim heap there.
const MaxPosts = 4096
var
  postLock: Lock
  posts: array[MaxPosts, tuple[fn: pointer, payload: pointer]]
  postCount: Atomic[int]
  posterToken: int
initLock(postLock)

proc testPost(poster: pointer, fn: pointer, payload: pointer) {.cdecl, gcsafe, raises: [].} =
  {.cast(gcsafe).}:
    doAssert poster == addr posterToken
    acquire(postLock)
    let n = postCount.load
    if n < MaxPosts:
      posts[n] = (fn, payload)
      postCount.store(n + 1)
    release(postLock)

# Never called: the suite reads the posts itself. Three, so a post names its kind.
proc onReply(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  discard

proc onEvent(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  discard

proc onOutbound(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  discard

var taken = 0 ## the posts read so far; the suite's thread only

proc take(i: int): Posted =
  ## Post `i`, read and freed as the module's callbacks do.
  acquire(postLock)
  let (fn, payload) = posts[i]
  release(postLock)
  let kind =
    if fn == cast[pointer](onReply):
      pkReply
    elif fn == cast[pointer](onEvent):
      pkEvent
    elif fn == cast[pointer](onOutbound):
      pkOutbound
    else:
      raiseAssert "a post with an unknown callback"
  let head = cast[ptr Head](payload)
  result = Posted(
    kind: kind, ticket: head.ticket, status: head.status, text: newString(int(head.len))
  )
  if head.len > 0:
    copyMem(
      addr result.text[0],
      cast[pointer](cast[uint](payload) + uint(sizeof(Head))),
      int(head.len),
    )
  let nul = cast[ptr char](cast[uint](payload) + uint(sizeof(Head)) + uint(head.len))
  doAssert nul[] == '\0'
  cFree(payload)

proc sync(meth, args: string): string =
  ## `lcn_provider_dispatch_sync`'s text, "<null>" for a null.
  let p = lcnProviderDispatchSync(meth.cstring, args.cstring)
  if p.isNil:
    return "<null>"
  result = $p
  lcnProviderStringFree(p)

proc tstrInner(reply: string): JsonNode =
  ## A `tstr` reply's inner document.
  let outer = parseJson(reply)
  doAssert outer.kind == JString, reply
  parseJson(outer.getStr)

# The script: lez_rln_module as the crate's client expects it ---------------------------

var
  funded = false
  calls: seq[string] ## lez's methods, in the order called
  held: seq[uint64] ## the shim tickets of the calls held unanswered
  replies: seq[Posted] ## the lane replies, in order
  events: seq[Posted]

proc answerFor(meth: string, args: JsonNode): string =
  ## lez_rln_module's value for `meth(args)`, or "" for its failure.
  case meth
  of "use_network":
    $(%*{
      "accepted": true, "detail": "", "network": "devnet", "retry": false, "source": "test"
    })
  of "get_valid_roots":
    $(%*{"depth": 10, "valid_roots": [Root]})
  of "wallet_status":
    $(%*{"detail": "", "network": "devnet", "payer": Payer, "ready": true, "state": "ready"})
  of "check_registry":
    $(%*{"status": "ok"})
  of "get_registry_bounds":
    $(%*{"max_rate_limit": 100, "min_rate_limit": 1, "price_per_unit": "1000"})
  of "get_fee_state":
    $(%*{"height": 5, "next_base_fee_exec_ceiling": 9, "next_base_fee_stor_ceiling": 1})
  of "get_native_balance":
    $(%*{"account": Payer, "balance": (if funded: "1000000000000000" else: "0")})
  of "register_member":
    $(%*{"leaf_index": 3, "pending": true, "tx_result": "{}"})
  of "get_membership":
    $(%*{"leaf_index": 3, "rate_limit": RateLimit, "registered": true, "state": "active"})
  else:
    ""

proc answer(p: Posted) =
  ## One outbound call: `{"a":<args' JSON text>,"m":<method>,"t":<target>}`.
  let doc = parseJson(p.text)
  doAssert doc["t"].getStr == "liblogos_lez_rln_module", p.text
  let meth = doc["m"].getStr
  let args = parseJson(doc["a"].getStr)
  calls.add meth
  if meth == "get_valid_roots" and args[0].getStr == HeldAccount:
    held.add p.ticket
    return
  lcnShimReply(p.ticket, 1, cstring($(%answerFor(meth, args))))

proc pump() =
  ## Reads every new post: answers the outbound calls, keeps the replies and events.
  while taken < postCount.load:
    let p = take(taken)
    inc taken
    case p.kind
    of pkOutbound: answer(p)
    of pkReply: replies.add p
    of pkEvent: events.add p

proc pumpUntil(ms: int, cond: proc(): bool): bool =
  let deadline = getMonoTime() + initDuration(milliseconds = ms)
  while true:
    pump()
    if cond():
      return true
    if getMonoTime() > deadline:
      return false
    sleep(20)

proc replyFor(ticket: uint64): int =
  for i, r in replies:
    if r.ticket == ticket:
      return i
  -1

var nextTicket = 100'u64

proc call(meth: string, args: JsonNode, ms = 10_000): Posted =
  ## One call through the lanes, the script answering lez meanwhile.
  inc nextTicket
  let t = nextTicket
  doAssert lcnProviderDispatch(meth.cstring, cstring($args), t) == 0
  doAssert pumpUntil(ms, proc(): bool = replyFor(t) >= 0), meth & " had no reply"
  replies[replyFor(t)]

proc provisioning(): JsonNode =
  ## `get_membership_state`'s provisioning view for the registry, or null.
  let r = call("get_membership_state", %*[Registry, Scope])
  doAssert r.status == 0
  tstrInner(r.text){"provisioning"}

proc count(meth: string): int =
  for c in calls:
    if c == meth:
      inc result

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
