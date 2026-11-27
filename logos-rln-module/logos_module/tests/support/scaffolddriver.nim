## The implementation suites' driver for the scaffold (rust/provider_gen.rs) over the crate:
## its C entry points, a post function standing in for the kit's `lcn_kit_post`, and a script
## standing in for lez_rln_module (plan §8; G539; S5's driver, grown) [IMPL].
##
## The post function records each post, and the suite's thread reads them. The outbound calls
## the scaffold posts are answered by the script, with `lcn_shim_reply` as the module's route
## code answers them. The script is a stub of the chain: no registry and no transaction. The
## chain path is N-5d.7's.
##
## Each process starts the crate once (G111), so a suite that needs a second start is a file of
## its own.

import std/[atomics, json, locks, monotimes, os, strutils, times]

type
  PostCallback* = proc(payload: pointer) {.cdecl, gcsafe, raises: [].}
  Head {.bycopy.} = object
    ticket: uint64
    status: uint32
    len: uint32

  PostKind* = enum
    pkReply
    pkEvent
    pkOutbound

  Posted* = object
    kind*: PostKind
    ticket*: uint64
    status*: uint32
    text*: string

  CallFn* = proc(
    user: pointer, target, meth, args: cstring, timeoutMs: cint, ticket: uint64
  ): cint {.cdecl, gcsafe, raises: [].}

proc lcnProviderInit*(
  modulePath, instanceId, persistencePath: cstring,
  post, poster, replyCallback, eventCallback, outboundCallback: pointer,
  fastWorkers, generalWorkers, readyTimeoutMs: cint,
  startConfigJson: cstring,
  startReply: ptr cstring,
): cint {.importc: "lcn_provider_init", cdecl.}

proc lcnProviderDispatch*(
  meth, argsJson: cstring, ticket: uint64
): cint {.importc: "lcn_provider_dispatch", cdecl.}

proc lcnProviderDispatchSync*(
  meth, argsJson: cstring
): cstring {.importc: "lcn_provider_dispatch_sync", cdecl.}

proc lcnProviderStringFree*(s: cstring) {.importc: "lcn_provider_string_free", cdecl.}
proc lcnProviderLane*(meth: cstring): cint {.importc: "lcn_provider_lane", cdecl.}
proc lcnProviderShutdown*(waitMs: cint): cint {.importc: "lcn_provider_shutdown", cdecl.}
proc lcnShimReply*(ticket: uint64, ok: cint, json: cstring) {.importc: "lcn_shim_reply", cdecl.}
proc lcnShimSetTransport*(
  call: CallFn, user: pointer
) {.importc: "lcn_shim_set_transport", cdecl.}
proc cFree(p: pointer) {.importc: "free", header: "<stdlib.h>".}

const
  Account* = repeat("ab", 32)
  Registry* = "logos:devnet:" & Account
  HeldAccount* = repeat("cd", 32)
  HeldRegistry* = "logos:devnet:" & HeldAccount
  Scope* = repeat("01", 32)
  Payer* = repeat("ef", 32)
  Root* = repeat("00", 31) & "01"
  RateLimit* = 5

# The posts: written on the scaffold's threads, so no Nim heap there.
const MaxPosts = 4096
var
  postLock: Lock
  posts: array[MaxPosts, tuple[fn: pointer, payload: pointer]]
  postCount*: Atomic[int]
  posterToken*: int
initLock(postLock)

proc testPost*(poster: pointer, fn: pointer, payload: pointer) {.cdecl, gcsafe, raises: [].} =
  {.cast(gcsafe).}:
    doAssert poster == addr posterToken
    acquire(postLock)
    let n = postCount.load
    if n < MaxPosts:
      posts[n] = (fn, payload)
      postCount.store(n + 1)
    release(postLock)

# Never called: the suite reads the posts itself. Three, so a post names its kind.
proc onReply*(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  discard

proc onEvent*(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  discard

proc onOutbound*(payload: pointer) {.cdecl, gcsafe, raises: [].} =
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

proc sync*(meth, args: string): string =
  ## `lcn_provider_dispatch_sync`'s text, "<null>" for a null.
  let p = lcnProviderDispatchSync(meth.cstring, args.cstring)
  if p.isNil:
    return "<null>"
  result = $p
  lcnProviderStringFree(p)

proc tstrInner*(reply: string): JsonNode =
  ## A `tstr` reply's inner document.
  let outer = parseJson(reply)
  doAssert outer.kind == JString, reply
  parseJson(outer.getStr)

# The script: lez_rln_module as the crate's client expects it ---------------------------

var
  funded* = false
  calls*: seq[string] ## lez's methods, in the order called
  held*: seq[uint64] ## the shim tickets of the calls held unanswered
  replies*: seq[Posted] ## the lane replies, in order
  events*: seq[Posted]

proc answerFor*(meth: string, args: JsonNode): string =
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

proc pump*() =
  ## Reads every new post: answers the outbound calls, keeps the replies and events.
  while taken < postCount.load:
    let p = take(taken)
    inc taken
    case p.kind
    of pkOutbound: answer(p)
    of pkReply: replies.add p
    of pkEvent: events.add p

proc pumpUntil*(ms: int, cond: proc(): bool): bool =
  let deadline = getMonoTime() + initDuration(milliseconds = ms)
  while true:
    pump()
    if cond():
      return true
    if getMonoTime() > deadline:
      return false
    sleep(20)

proc replyFor*(ticket: uint64): int =
  for i, r in replies:
    if r.ticket == ticket:
      return i
  -1

var nextTicket* = 100'u64

proc call*(meth: string, args: JsonNode, ms = 10_000): Posted =
  ## One call through the lanes, the script answering lez meanwhile.
  inc nextTicket
  let t = nextTicket
  doAssert lcnProviderDispatch(meth.cstring, cstring($args), t) == 0
  doAssert pumpUntil(ms, proc(): bool = replyFor(t) >= 0), meth & " had no reply"
  replies[replyFor(t)]

proc provisioning*(): JsonNode =
  ## `get_membership_state`'s provisioning view for the registry, or null.
  let r = call("get_membership_state", %*[Registry, Scope])
  doAssert r.status == 0
  tstrInner(r.text){"provisioning"}

proc count*(meth: string): int =
  for c in calls:
    if c == meth:
      inc result
