## The rln → lez_rln_module route (plan §3.2; DECISIONS G539), on the module thread.
##
## The scaffold is the shim's transport: the crate's typed client calls it on the crate's own
## thread, and it posts each call here (`onOutbound`). Here the call is decoded into
## lez_rln_module's typed request (lezwire.nim), sent with `invokeAsync` over the instance's
## route to lez_rln_module, and answered with `lcn_shim_reply`, which runs the crate's callback
## on the shim's callback thread (F8.3). Payloads go between the two module processes; the
## Runtime only sets up the route.
##
## The route opens at the first call [IMPL]: `establish_route` as a prepared Runtime Control
## call (never a blocking one on this thread), then `materialize`. Calls that come while it
## opens wait for it. A route that cannot be opened, or that ends, answers its calls with the
## SDK's no-client text, so the crate drops its client (F8.4); the next call opens the route
## again.

{.push raises: [], gcsafe.}

import std/json
import pkg/results
import pkg/chronos
import logos_sdk_common/cbor
import logos_sdk_common/iface/[accept, surface]
import logos_sdk/kit/routes

import ../../generated/[rln_module_kit, lez_rln_module_calls]
import ./[census, lezwire]

export lezwire

const LezContract = staticRead("../../../../logos-lez-rln-module/logos_module/lez_rln_module.cddl")
  ## lez_rln_module's contract, the same text `generated/lez_rln_module_calls.nim` is
  ## generated from: its root and construction input are recomputed from it.

type
  Opened = Result[RouteHandle, InvocationFailure]
  OpenFuture = Future[Opened].Raising([])

  EstablishState = ref object
    fut: Future[Result[LogosNSRuntimeControlEstablishRouteResponse, InvocationFailure]].Raising(
      []
    )

  OutHead {.bycopy.} = object
    ## The scaffold's posted block (rust/provider_gen.rs `LcnReply`).
    ticket: uint64
    status: uint32
    len: uint32

var
  routeSet {.threadvar.}: RouteSet
  lezRoute {.threadvar.}: RouteHandle ## nil: none open
  ended {.threadvar.}: RouteHandle ## a route that ended, released at the next call
  opening {.threadvar.}: OpenFuture ## nil, or the open in progress
  lezRoot {.threadvar.}: ContractRoot
  lezSchema {.threadvar.}: seq[byte] ## empty until first computed
  closed {.threadvar.}: bool
  logFn {.threadvar.}: proc(msg: string) {.gcsafe, raises: [].}

proc lcnShimReply(ticket: uint64, ok: cint, json: cstring) {.importc: "lcn_shim_reply", cdecl.}

proc cFree(p: pointer) {.importc: "free", header: "<stdlib.h>".}

proc answer(ticket: uint64, r: ShimReply) =
  lcnShimReply(ticket, cint(r.ok), r.text.cstring)

proc note(msg: string) =
  if not logFn.isNil:
    logFn(msg)

proc lezContract(): Result[(ContractRoot, seq[byte]), string] =
  ## lez_rln_module's contract root and construction input, from its text.
  if lezSchema.len > 0:
    return ok((lezRoot, lezSchema))
  let set = ?acceptContractSet(LezContract)
  let schema = encodeCbor(?schemaResponse(set, set.primary.root))
  lezRoot = set.primary.root
  lezSchema = schema
  ok((lezRoot, lezSchema))

proc onLezEnd(code: ErrorCode, user: pointer) {.nimcall, gcsafe, raises: [].} =
  ## The route ended (lez_rln_module stopped, or its process went away): the next call
  ## releases it, outside its own end callback (INTERFACE l.1934-1940), and opens it again.
  if not lezRoute.isNil:
    ended = lezRoute
  lezRoute = nil
  note("the route to lez_rln_module ended (" & $code & ")")

proc onEstablished(
    outcome: Result[LogosNSRuntimeControlEstablishRouteResponse, InvocationFailure],
    user: pointer,
) {.nimcall, gcsafe, raises: [].} =
  let s {.cursor.} = cast[EstablishState](user)
  if not s.fut.finished():
    s.fut.complete(outcome)

proc openLez(): Future[Opened] {.async: (raises: []).} =
  let (root, schema) = lezContract().valueOr:
    return Opened.err(moduleError("lez_rln_module's contract: " & error))
  let req = LogosNSRuntimeControlEstablishRouteRequest(
    request_key: freshKey(),
    contract: SchemaCommitment(schema_root: @root),
    cardinality: LogosNSRuntimeControlProviderRequirementCardinality(
      kind: Cardinality.Single
    ),
    provider: Opt.none(LogosNSRuntimeModuleProviderAddress),
    access: LogosNSRuntimeControlRouteAccess(),
  )
  let s = EstablishState(
    fut: Future[Result[LogosNSRuntimeControlEstablishRouteResponse, InvocationFailure]].Raising(
      []
    ).init("rln_module.establish", {FutureFlag.OwnCancelSchedule})
  )
  GC_ref(s)
  let c = routeSet.prepareRc(
    "establish_route",
    req,
    LogosNSRuntimeControlEstablishRouteResponse,
    onEstablished,
    cast[pointer](s),
  ).valueOr:
    GC_unref(s)
    return Opened.err(error)
  c.submit()
  let resp = await s.fut
  discard routeSet.release(c)
  GC_unref(s)
  let r = ?resp
  if r.continuations.len > 0 or r.routes.len != 1:
    return Opened.err(
      moduleError(
        "establish_route answered " & $r.routes.len & " routes and " & $r.continuations.len &
          " continuations for lez_rln_module"
      )
    )
  let rec = r.routes[0]
  if rec.state.kind != LogosNSRuntimeControlRouteStateKind.Ready:
    return Opened.err(moduleError("the route to lez_rln_module is " & $rec.state.kind))
  routeSet.materialize(rec.route, root, schema, onLezEnd, nil)

proc ensureRoute(): Future[Opened] {.async: (raises: []).} =
  if closed:
    return Opened.err(failure(ecNotReady, "rln_module is stopping"))
  if not ended.isNil:
    discard routeSet.release(ended)
    ended = nil
  if not lezRoute.isNil:
    return Opened.ok(lezRoute)
  if opening.isNil or opening.finished():
    opening = openLez()
  let fut = opening
  let r = await fut
  if r.isOk and lezRoute.isNil and not closed:
    lezRoute = r.get
  if lezRoute.isNil:
    return Opened.err(
      if r.isErr: r.error else: failure(ecNotReady, "the route to lez_rln_module ended")
    )
  Opened.ok(lezRoute)

template send(h: RouteHandle, req: untyped, timeoutMs: uint64): ShimReply =
  shimReplyOf(await invokeAsync(h, req, timeoutMs))

proc forward(ticket: uint64, meth, args: string, timeoutMs: uint64) {.async: (raises: []).} =
  let call = decodeCall(meth, args).valueOr:
    tally("not_sent", meth & "/undecodable")
    answer(ticket, ShimReply(ok: ReplyError, text: error))
    return
  let h = (await ensureRoute()).valueOr:
    tally("not_sent", meth & "/no_route")
    note("no route to lez_rln_module for " & meth & ": " & error.message.get($error.code))
    answer(ticket, noClient(error.message.get($error.code)))
    return
  # Counted once here, before the one `send` below (the census, G656).
  tally("sent", meth)
  let reply =
    case call.kind
    of lcGetValidRoots: send(h, call.getValidRoots, timeoutMs)
    of lcGetMerkleProofs: send(h, call.getMerkleProofs, timeoutMs)
    of lcRegisterMember: send(h, call.registerMember, timeoutMs)
    of lcGetNativeBalance: send(h, call.getNativeBalance, timeoutMs)
    of lcGetMembership: send(h, call.getMembership, timeoutMs)
    of lcGetRegistryBounds: send(h, call.getRegistryBounds, timeoutMs)
    of lcWalletStatus: send(h, call.walletStatus, timeoutMs)
    of lcUseNetwork: send(h, call.useNetwork, timeoutMs)
    of lcGetFeeState: send(h, call.getFeeState, timeoutMs)
    of lcCheckRegistry: send(h, call.checkRegistry, timeoutMs)
  if reply.ok == ReplyError:
    # The invocation failed (a route that ended, a provider that stopped): the call may or
    # may not have reached lez (INTERFACE l.2026), so the census counts it apart.
    tally("send_failed", meth)
  answer(ticket, reply)

proc onOutbound*(payload: pointer) {.lcnModuleThread.} =
  ## One outbound call, posted by the scaffold. Copies it, zeroes and frees the block
  ## (DECISIONS G276), and sends it.
  let head = cast[ptr OutHead](payload)
  let n = int(head.len)
  var text = newString(n)
  if n > 0:
    copyMem(addr text[0], cast[pointer](cast[uint](payload) + uint(sizeof(OutHead))), n)
  let ticket = head.ticket
  let timeoutMs = uint64(head.status)
  zeroMem(payload, sizeof(OutHead) + n + 1)
  cFree(payload)
  let doc =
    try:
      parseJson(text)
    except CatchableError:
      tally("not_sent", "?/unreadable")
      answer(ticket, ShimReply(ok: ReplyError, text: "an unreadable outbound call"))
      return
  let t = doc{"t"}
  let m = doc{"m"}
  let a = doc{"a"}
  if t.isNil or m.isNil or a.isNil or t.kind != JString or m.kind != JString or
      a.kind != JString:
    tally("not_sent", (if not m.isNil and m.kind == JString: m.getStr else: "?") & "/unreadable")
    answer(ticket, ShimReply(ok: ReplyError, text: "an unreadable outbound call"))
    return
  if t.getStr != LezModuleName:
    # rln_module's one route is to lez_rln_module; the gifter is not ported (§3.4).
    tally("not_sent", m.getStr & "/other_target")
    answer(ticket, noClient("rln_module has no route to it", t.getStr))
    return
  asyncSpawn forward(ticket, m.getStr, a.getStr, timeoutMs)

proc openRoutes*(
    services: ModuleServices, log: proc(msg: string) {.gcsafe, raises: [].}
): Result[void, InvocationFailure] =
  ## `_init`: the instance's route set. No route is opened yet.
  routeSet = ?newRouteSet(services)
  logFn = log
  closed = false
  ok()

proc closeRoutes*() =
  ## `_destroy`: every call still waiting was failed by the shim (`ChannelClosed`); the set
  ## releases the route and every call it holds.
  closed = true
  lezRoute = nil
  ended = nil
  if not routeSet.isNil:
    discard routeSet.close()
    routeSet = nil
