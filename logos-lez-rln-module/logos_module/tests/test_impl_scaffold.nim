## lez_rln_module's implementation suite: the scaffold (rust/provider_gen.rs) over the crate,
## linked with the stub `wallet_ffi` (plan §8; G539) [IMPL]. Its C entry points are called
## directly: the reply bytes, the lanes, one start per process, the replies posted back, and
## a reply that comes after `_destroy` dropped. The post function here stands in for the
## kit's `lcn_kit_post`: it records each post, and the suite's thread reads them.
##
## Loopback only. The late-reply case holds a TCP listener that never accepts, so the crate's
## `get_fee_state` connects and then waits out its 10 s read bound (fee_state.rs:27).

import std/[atomics, json, locks, monotimes, net, os, posix, tempfiles, times]
import unittest2
import pkg/results
import ../src/module/home

type
  PostCallback = proc(payload: pointer) {.cdecl, gcsafe, raises: [].}
  ReplyHead {.bycopy.} = object
    ticket: uint64
    status: uint32
    len: uint32

  Posted = object
    ticket: uint64
    status: uint32
    text: string

proc lcnProviderInit(
  modulePath, instanceId, persistencePath: cstring,
  post, poster, callback: pointer,
  fastWorkers, generalWorkers, readyTimeoutMs: cint,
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
proc cFree(p: pointer) {.importc: "free", header: "<stdlib.h>".}

# The posts: written on the scaffold's lane threads, so no Nim heap there.
const MaxPosts = 64
var
  postLock: Lock
  posts: array[MaxPosts, tuple[fn: pointer, payload: pointer]]
  postCount: Atomic[int]
  posterToken: int
initLock(postLock)

proc testPost(
    poster: pointer, fn: pointer, payload: pointer
) {.cdecl, gcsafe, raises: [].} =
  {.cast(gcsafe).}:
    doAssert poster == addr posterToken
    acquire(postLock)
    let n = postCount.load
    if n < MaxPosts:
      posts[n] = (fn, payload)
      postCount.store(n + 1)
    release(postLock)

proc testCallback(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  discard # never called: the suite reads the posts itself

proc take(i: int): Posted =
  ## Post `i`: its reply read and freed, as the module's `onReply` does.
  acquire(postLock)
  let (fn, payload) = posts[i]
  release(postLock)
  doAssert fn == cast[pointer](testCallback)
  let head = cast[ptr ReplyHead](payload)
  result =
    Posted(ticket: head.ticket, status: head.status, text: newString(int(head.len)))
  if head.len > 0:
    copyMem(
      addr result.text[0],
      cast[pointer](cast[uint](payload) + uint(sizeof(ReplyHead))),
      int(head.len),
    )
  let nul =
    cast[ptr char](cast[uint](payload) + uint(sizeof(ReplyHead)) + uint(head.len))
  doAssert nul[] == '\0'
  cFree(payload)

proc waitPosts(n: int, ms: int): bool =
  let deadline = getMonoTime() + initDuration(milliseconds = ms)
  while postCount.load < n:
    if getMonoTime() > deadline:
      return false
    sleep(5)
  true

proc sync(meth, args: string): string =
  ## `lcn_provider_dispatch_sync`'s text, "<null>" for a null.
  let p = lcnProviderDispatchSync(meth.cstring, args.cstring)
  if p.isNil:
    return "<null>"
  result = $p
  lcnProviderStringFree(p)

proc silentListener(): (Socket, int) =
  ## A loopback TCP listener that never accepts: a connect succeeds, a read waits.
  let sock = newSocket()
  sock.bindAddr(Port(0), "127.0.0.1")
  sock.listen(8)
  (sock, int(sock.getLocalAddr()[1]))

suite "lez_rln_module scaffold, before the start (G539) [IMPL]":
  test "the lanes: wallet_status and use_network fast, every chain-facing method general":
    check lcnProviderLane("wallet_status") == 1
    check lcnProviderLane("use_network") == 1
    for m in [
      "get_valid_roots", "get_merkle_proofs", "register_member", "get_native_balance",
      "get_membership", "get_registry_bounds", "get_fee_state", "check_registry",
    ]:
      checkpoint m
      check lcnProviderLane(m.cstring) == 0

  test "the reply bytes: a tstr method's reply is one JSON string literal of the crate's text":
    let r = sync("wallet_status", "[]")
    let outer = parseJson(r)
    check outer.kind == JString
    let doc = parseJson(outer.getStr)
    check doc["state"].getStr in ["pending", "failed"]
    check doc["ready"].getBool == false

  test "the reply bytes: an unknown method is null, wrong arguments the SDK's rejection object":
    check sync("no_such_method", "[]") == "<null>"
    check sync("wallet_status", "{}") == "<null>"
    let rej = parseJson(sync("get_valid_roots", "[]"))
    check rej.kind == JObject and rej.hasKey("code") and rej.hasKey("message")
    let typed = parseJson(sync("get_valid_roots", "[7]"))
    check typed.kind == JObject and typed.hasKey("code")

  test "register_member's own refusal of a bad commitment is the crate's empty text":
    let r = sync("register_member", """["", "", "zz", 1]""")
    check parseJson(r).getStr == ""

suite "lez_rln_module scaffold, started (G539, F8.2) [IMPL]":
  let state = createTempDir("lez-rln-scaffold-", "")
  discard posix.chmod(state.cstring, Mode(0o700))
  let (listener, port) = silentListener()
  let url = "http://127.0.0.1:" & $port
  doAssert prepareHome(state, Settings(sequencerUrl: Opt.some(url), logLevel: llWarn)).isOk

  test "a null poster or callback is refused":
    check lcnProviderInit(
      "",
      "",
      state.cstring,
      cast[pointer](testPost),
      nil,
      cast[pointer](testCallback),
      2,
      4,
      10_000,
    ) == 3
    check lcnProviderInit(
      "",
      "",
      state.cstring,
      cast[pointer](testPost),
      addr posterToken,
      nil,
      2,
      4,
      10_000,
    ) == 3

  test "the start, then no second start in the process":
    check lcnProviderInit(
      "",
      "",
      state.cstring,
      cast[pointer](testPost),
      addr posterToken,
      cast[pointer](testCallback),
      2,
      4,
      10_000,
    ) == 0
    check lcnProviderInit(
      "",
      "",
      state.cstring,
      cast[pointer](testPost),
      addr posterToken,
      cast[pointer](testCallback),
      2,
      4,
      10_000,
    ) == 2

  test "a call's reply is posted with its ticket":
    check lcnProviderDispatch("wallet_status", "[]", 7) == 0
    check waitPosts(1, 5_000)
    let p = take(0)
    check p.ticket == 7 and p.status == 0
    let doc = parseJson(parseJson(p.text).getStr)
    check doc["state"].getStr == "pending"

  test "an unknown method is posted as status 1, empty":
    check lcnProviderDispatch("no_such_method", "[]", 8) == 0
    check waitPosts(2, 5_000)
    let p = take(1)
    check p.ticket == 8 and p.status == 1 and p.text == ""

  test "arguments that are not a JSON array are refused at the dispatch":
    check lcnProviderDispatch("wallet_status", "{}", 9) == -2
    check lcnProviderDispatch("wallet_status", "not json", 9) == -2

  test "get_fee_state reads the configured sequencer, and its reply after _destroy is dropped":
    check lcnProviderDispatch("get_fee_state", "[]", 10) == 0
    check not waitPosts(3, 500) # held: the listener never answers
    let t0 = getMonoTime()
    let left = lcnProviderShutdown(200)
    let took = (getMonoTime() - t0).inMilliseconds
    check left >= 1 # the worker inside get_fee_state
    check took < 1_000
    check lcnProviderDispatch("wallet_status", "[]", 11) == -1
    sleep(11_500) # the crate's read bound, then some
    check postCount.load == 2

  listener.close()
  removeDir(state)
