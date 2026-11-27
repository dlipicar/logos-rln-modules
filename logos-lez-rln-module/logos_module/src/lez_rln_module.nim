## lez_rln_module v1: logos-lez-rln-module's crate (liblogos_lez_rln_module 5.1.0,
## unchanged) as a thread-confined kit module over lcn-rust-shim (plan §3.2, §3.4, §3.6,
## §3.8; DECISIONS G539-G543). The crate's staticlib is linked into this library with its
## scaffold (rust/provider_gen.rs) and LEZ v0.3.1's `wallet_ffi`.
##
## Every handler runs on the context's module thread and only queues the call on one of the
## scaffold's lanes (shim-owned Rust threads, where the crate's handlers block); the reply
## comes back through the kit's `lcn_kit_post` to `onReply`, on the module thread, which
## completes the handler's future. No Nim code runs on a Rust thread.
##
## `_init` checks the configuration, prepares the wallet home (src/module/home.nim), and
## starts the scaffold, whose `on_context_ready` (the crate's wallet bring-up, on its own
## thread) `_init` awaits with a bound. `_destroy` stops the registration queue (its tasks
## cancelled and awaited), then closes the lanes and waits 200 ms at most (F8.2): a handler
## still blocked, and the bring-up thread (no stop flag, L8), are left to the process's
## `_exit`. Placement `hosted_dynamic`, a process of its own (plan §3.2).
##
## `register_member` goes through src/module/payers.nim: one registration in flight at a time,
## since every registration's fee is paid by the module's own payer (DECISIONS G652-G655).

{.push raises: [], gcsafe.}

import std/[json, tables]
import pkg/results

import ../generated/lez_rln_module_kit
import ./module/[census, home, payers, replies]

export home.Settings

const
  ModuleVersion* = "0.1.0" ## [IMPL] lez_rln_module's own version
  CrateVersion* = "5.1.0" ## liblogos_lez_rln_module's, at logos-rln-modules d9f8b3d5
  FastWorkers = 2 ## [IMPL] the lane of `wallet_status` and `use_network`
  GeneralWorkers = 4 ## [IMPL] the lane of every chain-facing method
  ReadyTimeoutMs = 10_000 ## [IMPL] `on_context_ready`'s bound (F8.5)
  ShutdownWaitMs = 200 ## [IMPL] what `_destroy` waits for the lanes (F8.2)

type
  PostCallback = proc(payload: pointer) {.cdecl, gcsafe, raises: [].}

  ReplyHead {.bycopy.} = object
    ## The scaffold's `LcnReply` (rust/provider_gen.rs); `len` bytes and a NUL follow.
    ticket: uint64
    status: uint32
    len: uint32

  Pending = Future[Reply].Raising([CancelledError])

  LezRlnModule* = ref object
    services: ModuleServices
    settings: Settings
    home: string
    destroying: bool
    registrations: Registrations ## [G652] one registration in flight; nil once destroyed

proc lcnKitPost(
  poster: pointer, fn: PostCallback, payload: pointer
) {.importc: "lcn_kit_post", cdecl.}

proc lcnProviderInit(
  modulePath, instanceId, persistencePath: cstring,
  post, poster, callback: pointer,
  fastWorkers, generalWorkers, readyTimeoutMs: cint,
): cint {.importc: "lcn_provider_init", cdecl.}

proc lcnProviderDispatch(
  meth, argsJson: cstring, ticket: uint64
): cint {.importc: "lcn_provider_dispatch", cdecl.}

proc lcnProviderShutdown(waitMs: cint): cint {.importc: "lcn_provider_shutdown", cdecl.}

proc lcnProviderCounts(): cstring {.importc: "lcn_provider_counts", cdecl.}

proc lcnProviderStringFree(s: cstring) {.importc: "lcn_provider_string_free", cdecl.}

proc cFree(p: pointer) {.importc: "free", header: "<stdlib.h>".}

var
  pending {.threadvar.}: Table[uint64, Pending] ## the calls on the lanes, by ticket
  nextTicket {.threadvar.}: uint64
  logLevel {.threadvar.}: LogLevel

# Logging -----------------------------------------------------------------------------

proc log(level: LogLevel, msg: string) =
  ## The module's own lines, to standard error, each in one write: a Module Host's standard
  ## error is logosd's, shared with the other hosts, and the destroy line is read back (G656).
  if level < logLevel or logLevel == llNone:
    return
  try:
    stderr.write("lez_rln_module " & $level & ": " & msg & "\n")
  except IOError:
    discard

# Replies -----------------------------------------------------------------------------

proc onReply(payload: pointer) {.lcnModuleThread.} =
  ## A lane's reply, posted by the scaffold. Copies it, zeroes and frees the scaffold's
  ## block (DECISIONS G276), and completes the waiting call, if it still waits.
  let head = cast[ptr ReplyHead](payload)
  let n = int(head.len)
  var text = newString(n)
  if n > 0:
    copyMem(
      addr text[0], cast[pointer](cast[uint](payload) + uint(sizeof(ReplyHead))), n
    )
  let status =
    case head.status
    of 0: rsReply
    of 1: rsUnknownMethod
    else: rsTooLong
  let ticket = head.ticket
  zeroMem(payload, sizeof(ReplyHead) + n + 1)
  cFree(payload)
  let f = pending.getOrDefault(ticket)
  if not f.isNil and not f.finished():
    f.complete(Reply(status: status, text: text))

func codeOf(k: FailureKind): LezRlnFailureCodeKind =
  case k
  of fkFailed: LezRlnFailureCodeKind.Failed
  of fkTooLarge: LezRlnFailureCodeKind.Too_large
  of fkStopping: LezRlnFailureCodeKind.Stopping
  of fkInvalidCommitment: LezRlnFailureCodeKind.Invalid_commitment
  of fkInvalidRateLimit: LezRlnFailureCodeKind.Invalid_rate_limit
  of fkRegistryFull: LezRlnFailureCodeKind.Registry_full
  of fkTreeFull: LezRlnFailureCodeKind.Tree_full
  of fkInsufficientBalance: LezRlnFailureCodeKind.Insufficient_balance

func lezFailure*(r: Refusal): LezRlnFailure =
  LezRlnFailure(
    code: LezRlnFailureCode(kind: codeOf(r.kind)),
    detail:
      if r.detail.len == 0:
        Opt.none(string)
      else:
        Opt.some(r.detail),
  )

proc respond[T](
    R: typedesc[T], a: Result[Answer, InvocationFailure]
): Result[T, InvocationFailure] =
  ## The contract's response for `a`: `{ value }`, `{ failure }`, or the invocation's own
  ## failure (a cancelled call). A proc, so `a` is evaluated once whatever a caller passes
  ## (I191; rln_module's template form dispatched its calls twice).
  if a.isErr:
    return Result[T, InvocationFailure].err(a.error)
  let answer = a.get
  if answer.isOk:
    Result[T, InvocationFailure].ok(
      T(
        kind: typeof(default(T).kind).Map_value,
        arm_Map_value: typeof(default(T).arm_Map_value)(value: answer.get),
      )
    )
  else:
    Result[T, InvocationFailure].ok(
      T(
        kind: typeof(default(T).kind).Map_failure,
        arm_Map_failure:
          typeof(default(T).arm_Map_failure)(failure: lezFailure(answer.error)),
      )
    )

type Raw = object
  ## A lane's reply, or what kept the call from one.
  cancelled: bool ## the wait was cancelled; the crate's handler runs on, its reply dropped
  case dispatched: bool
  of true:
    reply: Reply
  of false:
    refused: Refusal ## the scaffold refused the call: nothing reached the crate

proc invokeRaw(
    m: LezRlnModule, meth: string, args: string, origin: string
): Future[Raw] {.async: (raises: []).} =
  ## Queues `meth(args)` on its lane and waits for the reply. The dispatch is made before the
  ## first await. A cancelled call leaves the crate's handler running; its reply is then
  ## dropped. `origin` keeps the census's dispatches apart (G656): `handler`, the queue's
  ## `queue_send` and its `queue_read`.
  if m.destroying:
    tally("refused", meth & "/" & origin & "/destroying")
    return Raw(dispatched: false, refused: refusal(fkStopping))
  inc nextTicket
  let ticket = nextTicket
  let f = Pending.init("lez_rln_module.invoke")
  pending[ticket] = f
  let rc = lcnProviderDispatch(meth.cstring, args.cstring, ticket)
  if rc == 0:
    tally("dispatched", meth & "/" & origin)
  else:
    tally("refused", meth & "/" & origin & "/rc" & $rc)
    pending.del(ticket)
    return Raw(
      dispatched: false,
      refused: refusal(
        if rc == -1: fkStopping else: fkFailed,
        "the scaffold refused the call (" & $rc & ")",
      ),
    )
  let reply =
    try:
      await f
    except CancelledError:
      pending.del(ticket)
      return Raw(dispatched: true, cancelled: true)
  pending.del(ticket)
  Raw(dispatched: true, reply: reply)

proc invoke(
    m: LezRlnModule, meth: string, args: string
): Future[Result[Answer, InvocationFailure]] {.async: (raises: []).} =
  ## `invokeRaw`, read as the method's typed result.
  type R = Result[Answer, InvocationFailure]
  let raw = await m.invokeRaw(meth, args, "handler")
  if not raw.dispatched:
    return R.ok(Answer.err(raw.refused))
  if raw.cancelled:
    return R.err(failure(ecCancelled, meth & " was cancelled"))
  R.ok(answerOf(meth, raw.reply))

# The registration queue's three calls (src/module/payers.nim) -----------------------------

proc registrationsOf(m: LezRlnModule): Registrations =
  let send = proc(call: RegisterCall): Future[SendOutcome] {.async: (raises: []).} =
    ## [G653] `register_member` on its lane; what its reply says was sent, and the reply's
    ## text, by which the queue knows the crate's shared in-flight reply.
    let raw = await m.invokeRaw(
      "register_member",
      argsJson([%call.config, %call.payer, %call.commitment, %call.rateLimit]),
      "queue_send",
    )
    if not raw.dispatched:
      return SendOutcome(answer: Answer.err(raw.refused), sent: snNothing)
    if raw.cancelled:
      return SendOutcome(answer: Answer.err(refusal(fkStopping)), cancelled: true)
    return SendOutcome(
      answer: answerOf("register_member", raw.reply),
      sent: sentOf(raw.reply),
      reply: (if raw.reply.status == rsReply: raw.reply.text else: ""),
    )
  let landed = proc(config, commitment: string): Future[bool] {.async: (raises: []).} =
    ## [G652] The membership is on the chain: `get_membership` answers `registered: true`.
    let raw =
      await m.invokeRaw("get_membership", argsJson([%config, %commitment]), "queue_read")
    if not raw.dispatched or raw.cancelled:
      return false
    let a = answerOf("get_membership", raw.reply)
    if a.isErr:
      return false
    try:
      let doc = parseJson(a.get)
      return doc.kind == JObject and doc{"registered"}.getBool(false)
    except CatchableError:
      return false
  Registrations.new(send, landed)

# Lifecycle ---------------------------------------------------------------------------

proc initModule(
    _: type LezRlnModule, init: ModuleInit, config: LezRlnConfiguration
): Result[LezRlnModule, InvocationFailure] =
  ## §3.8: the configuration, the wallet home, then the scaffold and the crate's bring-up.
  type R = Result[LezRlnModule, InvocationFailure]
  if init.stateDir.isNone:
    return R.err(failure(ecModule, "lez_rln_module needs a state directory"))
  let settings = settingsOf(config).valueOr:
    return R.err(failure(ecInvalidParams, "lez_rln_module's configuration: " & error))
  logLevel = settings.logLevel
  let set = crateEnvironmentSet()
  if set.isSome:
    return R.err(
      failure(
        ecModule,
        "lez_rln_module: the environment sets " & set.get &
          ", which would override the configured wallet; the Module Host's allow-list " &
          "keeps it out (L11)",
      )
    )
  let stateDir = init.stateDir.get
  let home = prepareHome(stateDir, settings).valueOr:
    return R.err(failure(ecModule, "lez_rln_module's wallet home: " & error))
  let rc = lcnProviderInit(
    "",
    "",
    stateDir.cstring,
    cast[pointer](lcnKitPost),
    cast[pointer](init.services.poster),
    cast[pointer](onReply),
    FastWorkers,
    GeneralWorkers,
    ReadyTimeoutMs,
  )
  case rc
  of 0:
    discard
  of 1:
    return R.err(
      failure(
        ecModule,
        "lez_rln_module: the crate's on_context_ready did not return within " &
          $ReadyTimeoutMs & " ms",
      )
    )
  of 2:
    return R.err(
      failure(
        ecModule,
        "lez_rln_module has already started in this process: one instance per process " &
          "lifetime (G111)",
      )
    )
  else:
    return R.err(failure(ecModule, "lez_rln_module: the scaffold refused to start"))
  log(
    llInfo,
    "started; wallet home " & home & ", sequencer " &
      settings.sequencerUrl.get("(unset)"),
  )
  let m = LezRlnModule(services: init.services, settings: settings, home: home)
  m.registrations = m.registrationsOf()
  R.ok(m)

proc destroyModule(m: LezRlnModule) {.async: (raises: []).} =
  ## §3.8: the kit has already answered the calls still outstanding NOT_READY and
  ## cancelled their handlers (G338). [G655] The registration queue's tasks are cancelled
  ## and awaited first (its sends, its polls and their timers); then the lanes close, and a
  ## reply that comes later is dropped.
  m.destroying = true
  await m.registrations.stop()
  # The queue's calls hold this module: the cycle ends here, not at the cycle collector.
  m.registrations = nil
  let left = lcnProviderShutdown(ShutdownWaitMs)
  # The census is read once every late entry is in (G656).
  let counts = lcnProviderCounts()
  let scaffold = if counts.isNil: "" else: $counts
  lcnProviderStringFree(counts)
  pending.clear()
  log(
    llInfo,
    "destroyed; lane workers still in a handler: " & $left & "; census " &
      censusJson(scaffold),
  )

# Methods -----------------------------------------------------------------------------

proc get_valid_roots(
    m: LezRlnModule, request: LezRlnGetValidRootsRequest, inv: Invocation
): Future[Result[LezRlnGetValidRootsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  tally("arrived", "get_valid_roots")
  let a = await m.invoke("get_valid_roots", argsJson([%request.rln_account_id_hex]))
  respond(LezRlnGetValidRootsResponse, a)

proc get_merkle_proofs(
    m: LezRlnModule, request: LezRlnGetMerkleProofsRequest, inv: Invocation
): Future[Result[LezRlnGetMerkleProofsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  tally("arrived", "get_merkle_proofs")
  let a = await m.invoke(
    "get_merkle_proofs",
    argsJson([%request.config_account_id, %request.leaf_indices_json]),
  )
  respond(LezRlnGetMerkleProofsResponse, a)

proc register_member(
    m: LezRlnModule, request: LezRlnRegisterMemberRequest, inv: Invocation
): Future[Result[LezRlnRegisterMemberResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  ## [G652] Through the queue: the call may wait for an earlier registration, holding no
  ## thread; the send belongs to the queue.
  type R = Result[Answer, InvocationFailure]
  tally("arrived", "register_member")
  if m.registrations.isNil:
    tally("queue", "stopping")
    return respond(LezRlnRegisterMemberResponse, R.ok(Answer.err(refusal(fkStopping))))
  var a = R.err(failure(ecCancelled, "register_member was cancelled"))
  try:
    let o = await m.registrations.register(
      RegisterCall(
        config: request.config_account_id,
        payer: request.payer_account_id,
        commitment: request.id_commitment_hex,
        rateLimit: request.rate_limit,
      )
    )
    if not o.cancelled:
      a = R.ok(o.answer)
  except CancelledError:
    discard
  respond(LezRlnRegisterMemberResponse, a)

proc get_native_balance(
    m: LezRlnModule, request: LezRlnGetNativeBalanceRequest, inv: Invocation
): Future[Result[LezRlnGetNativeBalanceResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  tally("arrived", "get_native_balance")
  let a = await m.invoke("get_native_balance", argsJson([%request.account_id]))
  respond(LezRlnGetNativeBalanceResponse, a)

proc get_membership(
    m: LezRlnModule, request: LezRlnGetMembershipRequest, inv: Invocation
): Future[Result[LezRlnGetMembershipResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  tally("arrived", "get_membership")
  let a = await m.invoke(
    "get_membership", argsJson([%request.config_account_id, %request.id_commitment_hex])
  )
  respond(LezRlnGetMembershipResponse, a)

proc get_registry_bounds(
    m: LezRlnModule, request: LezRlnGetRegistryBoundsRequest, inv: Invocation
): Future[Result[LezRlnGetRegistryBoundsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  tally("arrived", "get_registry_bounds")
  let a = await m.invoke("get_registry_bounds", argsJson([%request.config_account_id]))
  respond(LezRlnGetRegistryBoundsResponse, a)

proc wallet_status(
    m: LezRlnModule, request: LezRlnWalletStatusRequest, inv: Invocation
): Future[Result[LezRlnWalletStatusResponse, InvocationFailure]] {.async: (raises: []).} =
  tally("arrived", "wallet_status")
  let a = await m.invoke("wallet_status", argsJson([]))
  respond(LezRlnWalletStatusResponse, a)

proc use_network(
    m: LezRlnModule, request: LezRlnUseNetworkRequest, inv: Invocation
): Future[Result[LezRlnUseNetworkResponse, InvocationFailure]] {.async: (raises: []).} =
  tally("arrived", "use_network")
  let a = await m.invoke("use_network", argsJson([%request.reference]))
  respond(LezRlnUseNetworkResponse, a)

proc get_fee_state(
    m: LezRlnModule, request: LezRlnGetFeeStateRequest, inv: Invocation
): Future[Result[LezRlnGetFeeStateResponse, InvocationFailure]] {.async: (raises: []).} =
  tally("arrived", "get_fee_state")
  let a = await m.invoke("get_fee_state", argsJson([]))
  respond(LezRlnGetFeeStateResponse, a)

proc check_registry(
    m: LezRlnModule, request: LezRlnCheckRegistryRequest, inv: Invocation
): Future[Result[LezRlnCheckRegistryResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  tally("arrived", "check_registry")
  let a = await m.invoke("check_registry", argsJson([%request.config_account_id]))
  respond(LezRlnCheckRegistryResponse, a)

exportLezRlnModule(LezRlnModule)
