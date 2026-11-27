## rln_module v1: logos-rln-module's crate (liblogos_rln_module 0.12.0, unchanged) as a
## thread-confined kit module over lcn-rust-shim (plan §3.2, §3.4, §3.6, §3.8; DECISIONS
## G539-G543). The crate's staticlib is linked into this library with its scaffold
## (rust/provider_gen.rs).
##
## Every handler runs on the context's module thread and only queues the call on one of the
## scaffold's lanes (shim-owned Rust threads, where the crate's handlers block); the reply
## comes back through the kit's `lcn_kit_post` to `onReply`, on the module thread, which
## completes the handler's future. The crate's events and its calls to lez_rln_module come to
## the module thread the same way (`onEvent`, `lezroute.onOutbound`). No Nim code runs on a
## Rust thread.
##
## `_init` checks the configuration and the environment, opens the route set, and starts the
## scaffold, whose `on_context_ready` and the crate's `start` `_init` awaits with a bound.
## `_destroy` stops the crate in Fable's order (rust/provider_gen.rs `lcn_provider_shutdown`)
## and waits only for the crate's own 200 ms (F8.2): a handler still blocked, and a worker the
## crate detached, are left to the process's `_exit`. Placement `hosted_dynamic`, a process of
## its own (plan §3.2).

{.push raises: [], gcsafe.}

import std/[json, os, strutils, tables]
import pkg/results

import ../generated/rln_module_kit
import ./module/[replies, lezroute, settings]

const
  ModuleVersion* = "0.1.0" ## [IMPL] rln_module's own version
  CrateVersion* = "0.12.0" ## liblogos_rln_module's, at logos-rln-modules d9f8b3d5
  FastWorkers = 2 ## [IMPL] `validate_proof` and `get_epoch_quota` (F8.1; N-5d.4's measure)
  GeneralWorkers = 4 ## [IMPL] every other method
  ReadyTimeoutMs = 10_000 ## [IMPL] `on_context_ready` and `start` together (F8.5)
  ShutdownWaitMs = 200 ## [IMPL] what `_destroy` waits for the lanes (F8.2)

type
  PostCallback = proc(payload: pointer) {.cdecl, gcsafe, raises: [].}

  ReplyHead {.bycopy.} = object
    ## The scaffold's `LcnReply` (rust/provider_gen.rs); `len` bytes and a NUL follow.
    ticket: uint64
    status: uint32
    len: uint32

  Pending = Future[Reply].Raising([CancelledError])

  RlnModule* = ref object
    services: ModuleServices
    settings: Settings
    destroying: bool

proc lcnKitPost(
  poster: pointer, fn: PostCallback, payload: pointer
) {.importc: "lcn_kit_post", cdecl.}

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

proc lcnProviderShutdown(waitMs: cint): cint {.importc: "lcn_provider_shutdown", cdecl.}

proc lcnProviderStringFree(s: cstring) {.importc: "lcn_provider_string_free", cdecl.}

proc cFree(p: pointer) {.importc: "free", header: "<stdlib.h>".}

var
  pending {.threadvar.}: Table[uint64, Pending] ## the calls on the lanes, by ticket
  nextTicket {.threadvar.}: uint64
  logLevel {.threadvar.}: LogLevel
  current {.threadvar.}: RlnModule ## the instance, for the crate's events

# Logging -----------------------------------------------------------------------------

proc log(level: LogLevel, msg: string) =
  ## The module's own lines, to standard error.
  if level < logLevel or logLevel == llNone:
    return
  try:
    stderr.writeLine("rln_module ", $level, ": ", msg)
  except IOError:
    discard

proc logRoute(msg: string) {.gcsafe, raises: [].} =
  log(llInfo, msg)

# Posted blocks -------------------------------------------------------------------------

proc take(payload: pointer): (uint64, uint32, string) =
  ## Copies a posted block, zeroes and frees it (DECISIONS G276).
  let head = cast[ptr ReplyHead](payload)
  let n = int(head.len)
  var text = newString(n)
  if n > 0:
    copyMem(
      addr text[0], cast[pointer](cast[uint](payload) + uint(sizeof(ReplyHead))), n
    )
  result = (head.ticket, head.status, text)
  zeroMem(payload, sizeof(ReplyHead) + n + 1)
  cFree(payload)

proc onReply(payload: pointer) {.lcnModuleThread.} =
  ## A lane's reply: completes the waiting call, if it still waits.
  let (ticket, status, text) = take(payload)
  let s =
    case status
    of 0: rsReply
    of 1: rsUnknownMethod
    else: rsTooLong
  let f = pending.getOrDefault(ticket)
  if not f.isNil and not f.finished():
    f.complete(Reply(status: s, text: text))

proc onEvent(payload: pointer) {.lcnModuleThread.} =
  ## The crate's `membership_state_changed`, its five positional arguments as a JSON array.
  let (_, _, text) = take(payload)
  let m = current
  if m.isNil or m.destroying:
    return
  let ev =
    try:
      let a = parseJson(text)
      if a.kind != JArray or a.len != 5:
        raise newException(ValueError, "not five arguments")
      for x in a:
        if x.kind != JString:
          raise newException(ValueError, "an argument is not a string")
      RlnMembershipStateChangedEvent(
        registry_id: a[0].getStr,
        rln_identifier: a[1].getStr,
        membership_hash: a[2].getStr,
        state: a[3].getStr,
        previous: a[4].getStr,
      )
    except CatchableError as e:
      log(llWarn, "an unreadable membership_state_changed from the crate: " & e.msg)
      return
  let r = m.services.publish(ev)
  if r.isErr:
    log(llWarn, "membership_state_changed was not published: " & $r.error.code)

# Results -------------------------------------------------------------------------------

func classOf(c: FailureClass): RlnFailureClass =
  case c
  of fcNotReady: RlnFailureClass(kind: RlnFailureClassKind.Not_ready)
  of fcTransient: RlnFailureClass(kind: RlnFailureClassKind.Transient)
  of fcBudgetExhausted: RlnFailureClass(kind: RlnFailureClassKind.Budget_exhausted)
  of fcPermanent: RlnFailureClass(kind: RlnFailureClassKind.Permanent)

func kindOf(k: FailureKind): RlnFailureKind =
  let kk =
    case k
    of fkUnknownRegistry: RlnFailureKindKind.Unknown_registry
    of fkUnknownMembership: RlnFailureKindKind.Unknown_membership
    of fkProviderFailure: RlnFailureKindKind.Provider_failure
    of fkLocked: RlnFailureKindKind.Locked
    of fkBadPassword: RlnFailureKindKind.Bad_password
    of fkNoUsableMembership: RlnFailureKindKind.No_usable_membership
    of fkAmbiguousSelection: RlnFailureKindKind.Ambiguous_selection
    of fkInvalidArgument: RlnFailureKindKind.Invalid_argument
    of fkKeychainUnavailable: RlnFailureKindKind.Keychain_unavailable
    of fkInternal: RlnFailureKindKind.Internal
    of fkNotReady: RlnFailureKindKind.Not_ready
    of fkTransient: RlnFailureKindKind.Transient
    of fkBudgetExhausted: RlnFailureKindKind.Budget_exhausted
    of fkPermanent: RlnFailureKindKind.Permanent
    of fkStopping: RlnFailureKindKind.Stopping
    of fkTooLarge: RlnFailureKindKind.Too_large
    of fkMalformedReply: RlnFailureKindKind.Malformed_reply
  RlnFailureKind(kind: kk)

func rlnFailure*(r: Refusal): RlnFailure =
  RlnFailure(
    class: classOf(r.class),
    kind: kindOf(r.kind),
    message:
      if r.message.len == 0:
        Opt.none(string)
      else:
        Opt.some(r.message),
  )

template respond[T](R: typedesc[T], a: Result[Answer, InvocationFailure]): untyped =
  ## The contract's response for `a`: `{ value }`, `{ failure }`, or the invocation's own
  ## failure (a cancelled call).
  if a.isErr:
    Result[R, InvocationFailure].err(a.error)
  else:
    let answer = a.get
    if answer.isOk:
      Result[R, InvocationFailure].ok(
        R(
          kind: typeof(default(R).kind).Map_value,
          arm_Map_value: typeof(default(R).arm_Map_value)(value: answer.get),
        )
      )
    else:
      Result[R, InvocationFailure].ok(
        R(
          kind: typeof(default(R).kind).Map_failure,
          arm_Map_failure:
            typeof(default(R).arm_Map_failure)(failure: rlnFailure(answer.error)),
        )
      )

proc invoke(
    m: RlnModule, meth: string, args: string
): Future[Result[Answer, InvocationFailure]] {.async: (raises: []).} =
  ## Queues `meth(args)` on its lane and waits for the reply. A cancelled call leaves the
  ## crate's handler running; its reply is then dropped.
  type R = Result[Answer, InvocationFailure]
  if m.destroying:
    return R.ok(Answer.err(refusal(fcNotReady, fkStopping)))
  inc nextTicket
  let ticket = nextTicket
  let f = Pending.init("rln_module.invoke")
  pending[ticket] = f
  let rc = lcnProviderDispatch(meth.cstring, args.cstring, ticket)
  if rc != 0:
    pending.del(ticket)
    return R.ok(
      Answer.err(
        if rc == -1:
          refusal(fcNotReady, fkStopping)
        else:
          refusal(fcPermanent, fkInternal, "the scaffold refused the call (" & $rc & ")")
      )
    )
  let reply =
    try:
      await f
    except CancelledError:
      pending.del(ticket)
      return R.err(failure(ecCancelled, meth & " was cancelled"))
  pending.del(ticket)
  R.ok(answerOf(meth, reply))

# Lifecycle ---------------------------------------------------------------------------

proc checkStarted(text: string, config: RlnConfiguration): Result[void, string] =
  ## The crate's `start` reply: its success envelope, listing every configured registry in its
  ## canonical form. The crate skips an id it cannot read without saying so
  ## (lib.rs:1126-1138), so a configured id missing from its list fails `_init` [IMPL].
  let doc =
    try:
      parseJson(text)
    except CatchableError:
      return err("the crate's start answered " & (if text.len == 0: "nothing" else: text))
  if doc.kind != JObject or doc{"success"}.isNil or doc{"success"}.kind != JBool:
    return err("the crate's start answered " & text)
  if not doc{"success"}.getBool:
    let e = doc{"error"}
    return err("the crate refused to start: " & (if e.isNil: "" else: $e))
  let v = doc{"value"}
  let listed = if v.isNil: nil else: v{"registries"}
  var have: seq[string]
  if not listed.isNil and listed.kind == JArray:
    for x in listed:
      if x.kind == JString:
        have.add x.getStr
  var missing: seq[string]
  for r in config.registries.get(@[]):
    if registryCanonical(r.registry_id) notin have:
      missing.add r.registry_id
  if missing.len > 0:
    return err("the crate cannot read these registry ids: " & missing.join(", "))
  ok()

proc initModule(
    _: type RlnModule, init: ModuleInit, config: RlnConfiguration
): Result[RlnModule, InvocationFailure] =
  ## §3.8: the configuration and the environment, the route set, then the scaffold, the
  ## crate's `on_context_ready` and its `start`.
  type R = Result[RlnModule, InvocationFailure]
  if init.stateDir.isNone:
    return R.err(failure(ecModule, "rln_module needs a state directory"))
  let settings = settingsOf(config).valueOr:
    return R.err(failure(ecInvalidParams, "rln_module's configuration: " & error))
  logLevel = settings.logLevel
  let set = crateEnvironmentSet()
  if set.isSome:
    return R.err(
      failure(
        ecModule,
        "rln_module: the environment sets " & set.get &
          ", which would turn the crate's keystore auto-unlock off; the Module Host's " &
          "allow-list keeps it out (Q7 (a))",
      )
    )
  let stateDir = init.stateDir.get
  ?openRoutes(init.services, logRoute)
  let m = RlnModule(services: init.services, settings: settings)
  current = m
  var started: cstring = nil
  let rc = lcnProviderInit(
    "",
    "",
    stateDir.cstring,
    cast[pointer](lcnKitPost),
    cast[pointer](init.services.poster),
    cast[pointer](onReply),
    cast[pointer](onEvent),
    cast[pointer](onOutbound),
    FastWorkers,
    GeneralWorkers,
    ReadyTimeoutMs,
    settings.startConfig.cstring,
    addr started,
  )
  let startText = if started.isNil: "" else: $started
  if not started.isNil:
    lcnProviderStringFree(started)
  let failed =
    case rc
    of 0:
      checkStarted(startText, config).mapErr(
        proc(e: string): InvocationFailure =
          failure(ecInvalidParams, "rln_module: " & e)
      )
    of 1:
      Result[void, InvocationFailure].err(
        failure(
          ecModule,
          "rln_module: the crate's on_context_ready and start did not return within " &
            $ReadyTimeoutMs & " ms",
        )
      )
    of 2:
      Result[void, InvocationFailure].err(
        failure(
          ecModule,
          "rln_module has already started in this process: one instance per process " &
            "lifetime (G111)",
        )
      )
    else:
      Result[void, InvocationFailure].err(
        failure(ecModule, "rln_module: the scaffold refused to start")
      )
  if failed.isErr:
    m.destroying = true
    current = nil
    if rc == 0:
      discard lcnProviderShutdown(ShutdownWaitMs)
    closeRoutes()
    return R.err(failed.error)
  log(
    llInfo,
    "started; state directory " & stateDir & ", provision " & $config.provision &
      ", registries " & $config.registries.get(@[]).len,
  )
  R.ok(m)

proc destroyModule(m: RlnModule) =
  ## §3.8: the kit has already answered the calls still outstanding NOT_READY and cancelled
  ## their handlers (G338). The scaffold fails the outbound calls, stops the crate and closes
  ## the lanes; a reply that comes later is dropped.
  m.destroying = true
  current = nil
  let left = lcnProviderShutdown(ShutdownWaitMs)
  closeRoutes()
  pending.clear()
  log(llInfo, "destroyed; lane workers still in a handler: " & $left)

# Methods -----------------------------------------------------------------------------

template call(m: RlnModule, R: typedesc, meth: string, args: openArray[JsonNode]): untyped =
  respond(R, await m.invoke(meth, argsJson(args)))

proc unlock_keystore(
    m: RlnModule, request: RlnUnlockKeystoreRequest, inv: Invocation
): Future[Result[RlnUnlockKeystoreResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(m, RlnUnlockKeystoreResponse, "unlock_keystore", [%request.password])

proc lock_keystore(
    m: RlnModule, request: RlnLockKeystoreRequest, inv: Invocation
): Future[Result[RlnLockKeystoreResponse, InvocationFailure]] {.async: (raises: []).} =
  call(m, RlnLockKeystoreResponse, "lock_keystore", [])

proc unlock_keystore_auto(
    m: RlnModule, request: RlnUnlockKeystoreAutoRequest, inv: Invocation
): Future[Result[RlnUnlockKeystoreAutoResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(m, RlnUnlockKeystoreAutoResponse, "unlock_keystore_auto", [])

proc remember_keystore_password(
    m: RlnModule, request: RlnRememberKeystorePasswordRequest, inv: Invocation
): Future[Result[RlnRememberKeystorePasswordResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(m, RlnRememberKeystorePasswordResponse, "remember_keystore_password", [])

proc register_membership(
    m: RlnModule, request: RlnRegisterMembershipRequest, inv: Invocation
): Future[Result[RlnRegisterMembershipResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(
    m,
    RlnRegisterMembershipResponse,
    "register_membership",
    [%request.registry_id, %request.rln_identifier_hex, %request.options_json],
  )

proc get_membership_state(
    m: RlnModule, request: RlnGetMembershipStateRequest, inv: Invocation
): Future[Result[RlnGetMembershipStateResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(
    m,
    RlnGetMembershipStateResponse,
    "get_membership_state",
    [%request.registry_id, %request.rln_identifier_hex],
  )

proc get_memberships(
    m: RlnModule, request: RlnGetMembershipsRequest, inv: Invocation
): Future[Result[RlnGetMembershipsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(m, RlnGetMembershipsResponse, "get_memberships", [%request.registry_id])

proc select_membership(
    m: RlnModule, request: RlnSelectMembershipRequest, inv: Invocation
): Future[Result[RlnSelectMembershipResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(
    m,
    RlnSelectMembershipResponse,
    "select_membership",
    [%request.registry_id, %request.rln_identifier_hex, %request.selector_json],
  )

proc get_merkle_proof(
    m: RlnModule, request: RlnGetMerkleProofRequest, inv: Invocation
): Future[Result[RlnGetMerkleProofResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(
    m,
    RlnGetMerkleProofResponse,
    "get_merkle_proof",
    [%request.registry_id, %request.leaf_index],
  )

proc get_valid_roots(
    m: RlnModule, request: RlnGetValidRootsRequest, inv: Invocation
): Future[Result[RlnGetValidRootsResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(m, RlnGetValidRootsResponse, "get_valid_roots", [%request.registry_id])

proc generate_proof(
    m: RlnModule, request: RlnGenerateProofRequest, inv: Invocation
): Future[Result[RlnGenerateProofResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(
    m,
    RlnGenerateProofResponse,
    "generate_proof",
    [
      %request.registry_id,
      %request.rln_identifier_hex,
      %request.signal_hex,
      %request.timestamp,
    ],
  )

proc validate_proof(
    m: RlnModule, request: RlnValidateProofRequest, inv: Invocation
): Future[Result[RlnValidateProofResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(
    m,
    RlnValidateProofResponse,
    "validate_proof",
    [
      %request.registry_id,
      %request.rln_identifier_hex,
      %request.signal_hex,
      %request.timestamp,
      %request.proof_json,
    ],
  )

proc get_epoch_quota(
    m: RlnModule, request: RlnGetEpochQuotaRequest, inv: Invocation
): Future[Result[RlnGetEpochQuotaResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(
    m,
    RlnGetEpochQuotaResponse,
    "get_epoch_quota",
    [%request.registry_id, %request.rln_identifier_hex, %request.timestamp],
  )

proc get_registry_parameters(
    m: RlnModule, request: RlnGetRegistryParametersRequest, inv: Invocation
): Future[Result[RlnGetRegistryParametersResponse, InvocationFailure]] {.
    async: (raises: [])
.} =
  call(
    m,
    RlnGetRegistryParametersResponse,
    "get_registry_parameters",
    [%request.registry_id, %request.rln_identifier_hex],
  )

exportRlnModule(RlnModule)
