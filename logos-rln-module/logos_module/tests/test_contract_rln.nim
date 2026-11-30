## rln_module's contract suite (plan §8; planning's harness ruling of 2026-11-26) [IMPL]: the
## library at `RLN_LIBRARY`, loaded by path as the Runtime maps it and driven as a Module Host
## drives it, with core's `logos_sdk/testing/bypath` (T1) used as it is. Nothing of the module's
## or the kit's Nim procedures is linked: the library under test is that one parameter, with
## the contract it ships (`RLN_CONTRACT`). The generated types only encode requests and decode
## responses.
##
## rln_module is a consumer: its route to lez_rln_module opens at its first outbound call, and
## core's stand-in aborts on every Runtime Control operation. So by path it runs only what never
## reaches lez (plan §8, "Consumer side"): no registry tracked and `provision: false`, the
## configuration and environment failures, the keystore, the keychain mapping, and the typed
## failures and values the crate answers from local state (an untracked registry's membership
## state and epoch quota, an argument it refuses). The rln → lez cases, and the event, run in
## N-5d.7 under the Runtime until SDK-2's consumer stand-in lands. Every case runs in a child
## (`childCase`), one instance lifetime per process, its state directory 0700.
##
## On macOS the suite refuses to run unless its effective user is a Nix build user
## (support/keychainguard.nim).

import ./support/keychainguard

requireBuildUser()

when defined(posix):
  import std/[json, os, posix, strutils, tables, tempfiles, times]
  import unittest2
  import results
  import logos_sdk_common/cbor
  import logos_sdk_common/commitment
  import logos_sdk_common/iface/[accept, payload, provider]
  import logos_sdk_common/contracts/rc_types
  import logos_sdk_common/testing/[bypath, kitruntime]
  import ../generated/[rln_module_types, rln_module_configuration_types]

  const
    libraryVar = "RLN_LIBRARY"
    contractVar = "RLN_CONTRACT"
    stateVar = "RLN_TEST_STATE"
    Module = "rln_module"
    ## A `logos` registry id this build can read, and an application scope. Never tracked
    ## here: a tracked registry warms its roots through lez at once.
    Registry = "logos:devnet:" & repeat("ab", 32)
    Scope = repeat("01", 32)

  proc lib(): Library =
    load(getEnv(libraryVar), Module)

  proc stateDirFor(name: string): string =
    ## A state directory of the child's own, 0700 (condition 9).
    result = getEnv(stateVar) / name
    createDir(result)
    doAssert posix.chmod(result.cstring, Mode(0o700)) == 0

  proc configurationInput(value: seq[byte]): seq[byte] =
    ## One `configuration_input` of `value` (CONFIG §6), as a Runtime delivers it: the schema
    ## commitment recomputed from the configuration schema the package ships beside the
    ## contract (pins as data).
    let document =
      readFile(getEnv(contractVar).parentDir / "rln_module_configuration.cddl")
    let m = acceptContractSet(document).get.primary.model
    let commitment = LogosNSModuleConfigurationSchemaCommitment(
      schema_root: @(schemaRoot(m)),
      schema_subtree_root: @(declarationRoot(m, m.find("rln.configuration").get)),
    )
    encode(
      LogosNSModuleConfigurationConfigurationInput(
        schema_commitment: commitment, value: value, value_revision: 1
      )
    ).get

  proc configuration(c: RlnConfiguration): seq[byte] =
    configurationInput(encode(c).get)

  proc plain(): RlnConfiguration =
    ## No registry, nothing provisioned: nothing reaches lez. Logged at info: the destroy
    ## line, with its census, is written at info.
    RlnConfiguration(
      epoch_size_sec: 10,
      provision: false,
      log: Opt.some(
        RlnConfigLog(level: Opt.some(RlnConfigLogLevel(kind: RlnConfigLogLevelKind.Info)))
      ),
    )

  proc describe(f: AbiFailure): string =
    $f.code & " " & f.message.get("") & " " & f.reason

  proc started(l: Library, dir: string, config: seq[byte]): Instance =
    let s = l.start(input(stateDir = cstring(dir), configuration = config))
    need(s.isOk, "init failed: " & (if s.isErr: describe(s.error) else: ""))
    s.get

  proc refused(config: seq[byte], code: ErrorCode, why: string): string =
    ## The start refused with `code`; its message.
    let dir = stateDirFor("refused")
    let s = lib().start(input(stateDir = cstring(dir), configuration = config))
    need(s.isErr, why & ": started")
    need(s.error.code == code, why & ": " & describe(s.error))
    s.error.message.get("")

  proc freshAndDistinct(threads: seq[int]): bool =
    for i, t in threads:
      if t == getThreadId() or t in threads[0 ..< i]:
        return false
    true

  # The contract, as the SDK accepts it, and its checker (condition 7).
  proc binding(): ModuleBinding =
    acceptBinding(Module, Opt.some(readFile(getEnv(contractVar))), [], []).get

  proc conforms(meth: string, o: bypath.Outcome) =
    ## The call ended LOGOS_OK, and its response is one of the contract's.
    need(o.code == ecOk, meth & ": " & $o.code & " " & o.message)
    let v = validator(binding()).checkResult(meth, o.response)
    need(
      v.isOk,
      meth & "'s response is not the contract's: " & (if v.isErr: v.error.msg else: ""),
    )

  template valueOf(R: typedesc, o: bypath.Outcome): string =
    let r = R.decode(o.response)
    need(r.isOk, "undecodable " & $R)
    need(
      r.get.kind == typeof(r.get.kind).Map_value,
      $R & ": not a value: " &
        (if r.get.kind == typeof(r.get.kind).Map_failure: $r.get.arm_Map_failure.failure else: ""),
    )
    r.get.arm_Map_value.value

  template failureOf(R: typedesc, o: bypath.Outcome): RlnFailure =
    let r = R.decode(o.response)
    need(r.isOk, "undecodable " & $R)
    need(r.get.kind == typeof(r.get.kind).Map_failure, $R & ": not a failure")
    r.get.arm_Map_failure.failure

  proc now(): string =
    $getTime().toUnix

  # The cases, each run by a child ---------------------------------------------------------

  childCase "identity":
    let l = lib()
    need($l.name() == Module, $l.name())
    var n: csize_t
    let p = l.callSurface(addr n)
    let bytes = @(cast[ptr UncheckedArray[uint8]](p).toOpenArray(0, int(n) - 1))
    need(
      bytes == callSurfaceDescriptor(binding()).get,
      "the call surface is not the contract's",
    )
    # The exports are the ABI's: the scaffold, the shim and the kit's own symbols stay inside.
    for hidden in [
      "lcn_provider_init", "lcn_provider_dispatch", "lcn_provider_shutdown",
      "lcn_provider_counts", "lcn_shim_reply", "lcn_shim_shutdown", "lcn_shim_set_transport",
      "lcn_kit_post",
      "liblogos_rln_moduleNimMain",
    ]:
      need(l.handle.symAddr(cstring(hidden)) == nil, hidden & " is exported")

  childCase "lifecycle":
    var m = started(lib(), stateDirFor("lifecycle"), configuration(plain()))
    need(m.surface == viaDeferred)
    let lk = m.call("lock_keystore", encode(RlnLockKeystoreRequest()).get)
    conforms("lock_keystore", lk)
    need(parseJson(valueOf(RlnLockKeystoreResponse, lk)) == %*{"locked": true})
    let ls = m.call(
      "get_memberships", encode(RlnGetMembershipsRequest(registry_id: Registry)).get
    )
    conforms("get_memberships", ls)
    let all = parseJson(valueOf(RlnGetMembershipsResponse, ls))
    need(all == %*{"memberships": []}, $all)
    let st = m.call(
      "get_membership_state",
      encode(RlnGetMembershipStateRequest(registry_id: Registry, rln_identifier_hex: Scope)).get,
    )
    conforms("get_membership_state", st)
    let doc = parseJson(valueOf(RlnGetMembershipStateResponse, st))
    need(doc{"state"}.getStr == "unknown", $doc)
    m.stop()
    # init, the three calls and destroy (condition 8)
    need(m.threads.len == 5 and m.threads.freshAndDistinct, $m.threads)

  childCase "a result method's value is the crate's whole success envelope":
    var m = started(lib(), stateDirFor("quota"), configuration(plain()))
    let o = m.call(
      "get_epoch_quota",
      encode(
        RlnGetEpochQuotaRequest(registry_id: Registry, rln_identifier_hex: Scope, timestamp: now())
      ).get,
    )
    conforms("get_epoch_quota", o)
    let v = valueOf(RlnGetEpochQuotaResponse, o)
    need(v.startsWith("""{"error":null,"success":true,"value":{"""), v)
    let doc = parseJson(v)
    need(doc["value"]["remaining"].getInt == 0 and doc["value"]["rate_limit"].getInt == 0, v)
    m.stop()

  childCase "typed failures from local state":
    var m = started(lib(), stateDirFor("typed"), configuration(plain()))
    # A tstr method: the crate's in-band error object.
    let empty = m.call(
      "get_membership_state",
      encode(RlnGetMembershipStateRequest(registry_id: "", rln_identifier_hex: Scope)).get,
    )
    conforms("get_membership_state", empty)
    let f1 = failureOf(RlnGetMembershipStateResponse, empty)
    need(f1.kind.kind == RlnFailureKindKind.Invalid_argument, $f1.kind.kind)
    need(f1.class.kind == RlnFailureClassKind.Permanent, $f1.class.kind)
    let foreign = m.call(
      "get_membership_state",
      encode(
        RlnGetMembershipStateRequest(
          registry_id: "eip155:59144:0xB9cd878C90E49F797B4431fBF4fb333108CB90e6",
          rln_identifier_hex: Scope,
        )
      ).get,
    )
    conforms("get_membership_state", foreign)
    let f2 = failureOf(RlnGetMembershipStateResponse, foreign)
    need(f2.kind.kind == RlnFailureKindKind.Unknown_registry, $f2.kind.kind)
    need(f2.message.isSome and "eip155" in f2.message.get, $f2.message)
    # A result method: the error text inside the crate's failure envelope.
    let bad = m.call(
      "validate_proof",
      encode(
        RlnValidateProofRequest(
          registry_id: Registry,
          rln_identifier_hex: Scope,
          signal_hex: "00",
          timestamp: now(),
          proof_json: "{}",
        )
      ).get,
    )
    conforms("validate_proof", bad)
    let f3 = failureOf(RlnValidateProofResponse, bad)
    need(f3.kind.kind == RlnFailureKindKind.Invalid_argument, $f3.kind.kind)
    m.stop()

  childCase "the keystore: locked, then unlocked again":
    # A wrong password is `bad_password` only for a store holding a credential, which takes
    # a registration through lez: test_impl_scaffold covers it. An empty store takes any
    # password and keeps it (sealed_store/store.rs `unlock`), so none is tried here.
    let dir = stateDirFor("keystore")
    var m = started(lib(), dir, configuration(plain()))
    discard m.call("lock_keystore", encode(RlnLockKeystoreRequest()).get)
    # Remembering needs an unlocked store.
    let locked = m.call(
      "remember_keystore_password", encode(RlnRememberKeystorePasswordRequest()).get
    )
    conforms("remember_keystore_password", locked)
    let fl = failureOf(RlnRememberKeystorePasswordResponse, locked)
    need(fl.kind.kind == RlnFailureKindKind.Locked, $fl.kind.kind)
    let auto = m.call("unlock_keystore_auto", encode(RlnUnlockKeystoreAutoRequest()).get)
    conforms("unlock_keystore_auto", auto)
    discard valueOf(RlnUnlockKeystoreAutoResponse, auto)
    # The auto-unlock secret is the module's own file in its state directory (L10).
    need(fileExists(dir / "rln_autounlock.secret"))
    m.stop()

  childCase "the keychain: remember_keystore_password's typed failure":
    # Linux: the crate has no keychain backend. macOS: the real /usr/bin/security, run by a
    # Nix build user with no login keychain (the guard above), so the write fails.
    var m = started(lib(), stateDirFor("keychain"), configuration(plain()))
    let o = m.call(
      "remember_keystore_password", encode(RlnRememberKeystorePasswordRequest()).get
    )
    conforms("remember_keystore_password", o)
    let f = failureOf(RlnRememberKeystorePasswordResponse, o)
    need(f.kind.kind == RlnFailureKindKind.Keychain_unavailable, $f.kind.kind)
    echo "keychain: ", f.message.get("")
    m.stop()

  childCase "F8.7: provision is required":
    # Written by hand: the generated encoder needs `provision`.
    let value = encodeCbor(cborMap(@[(cbor("epoch_size_sec"), cbor(10))]))
    discard refused(configurationInput(value), ecInvalidParams, "no provision")

  childCase "Q7 (a): the crate's switch in the environment refuses the start":
    let msg = refused(configuration(plain()), ecModule, "LOGOS_RLN_DISABLE_AUTO_UNLOCK set")
    need("LOGOS_RLN_DISABLE_AUTO_UNLOCK" in msg, msg)

  childCase "a configuration outside the module's rules is invalid params":
    var zeroEpoch = plain()
    zeroEpoch.epoch_size_sec = 0
    var zeroGap = plain()
    zeroGap.max_epoch_gap = Opt.some(0'u32)
    var zeroRate = plain()
    zeroRate.rate_limit = Opt.some(0'u32)
    var blank = plain()
    blank.registries = Opt.some(@[RlnConfigRegistry(registry_id: "   ")])
    var zeroOverride = plain()
    zeroOverride.registries = Opt.some(
      @[RlnConfigRegistry(registry_id: Registry, epoch_size_sec: Opt.some(0'u32))]
    )
    for (c, why) in [
      (zeroEpoch, "epoch_size_sec 0"),
      (zeroGap, "max_epoch_gap 0"),
      (zeroRate, "rate_limit 0"),
      (blank, "a blank registry_id"),
      (zeroOverride, "a registry's epoch_size_sec 0"),
    ]:
      discard refused(configuration(c), ecInvalidParams, why)

  childCase "a registry id the crate cannot read fails _init":
    # The crate skips it without a word (lib.rs:1126-1138) and tracks nothing, so nothing
    # reaches lez; the module compares its start reply with the configuration.
    var c = plain()
    c.registries = Opt.some(@[RlnConfigRegistry(registry_id: "logos:devnet:not-hex")])
    let msg = refused(configuration(c), ecInvalidParams, "an unreadable registry id")
    need("logos:devnet:not-hex" in msg, msg)

  childCase "no configuration (NULL, 0)":
    # The module declares a configuration, so the kit refuses an init without one.
    let dir = stateDirFor("null")
    let s = lib().start(input(stateDir = cstring(dir)))
    need(s.isErr and s.error.code == ecInvalidParams, "started")

  childCase "no state directory":
    let c = configuration(plain())
    let s = lib().start(input(configuration = c))
    need(
      s.isErr and s.error.code == ecModule,
      if s.isErr:
        describe(s.error)
      else:
        "started",
    )

  childCase "one instance per process":
    let l = lib()
    var m = started(l, stateDirFor("first"), configuration(plain()))
    let dir = stateDirFor("second")
    let c = configuration(plain())
    let second = l.start(input(stateDir = cstring(dir), configuration = c))
    need(second.isErr and second.error.code == ecModule, "a second instance started")
    let o = m.call("lock_keystore", encode(RlnLockKeystoreRequest()).get)
    conforms("lock_keystore", o)
    m.stop()

  if caseName().len > 0:
    failCase("no case is named " & caseName())

  # The parent -----------------------------------------------------------------------------

  doAssert getEnv(libraryVar).len > 0, libraryVar & " names the library under test"
  doAssert fileExists(getEnv(contractVar)), contractVar & " names its contract"
  let stateBase = createTempDir("lcn-rln-", "")

  proc run(name: string, env: openArray[(string, string)] = []): ChildEnd =
    var all = @{stateVar: stateBase}
    for e in env:
      all.add e
    result = runChild(name, all, 120_000)
    checkpoint(name & ": " & result.describe)

  # The call census (DECISIONS G656; N-5d.7b plan draft 2 §2.3): each case's child writes it
  # in the module's destroy line, on standard error, which `output` holds.
  type Census = object
    left: int ## the lane workers still in a handler at the destroy; -1: unreadable
    counts: JsonNode

  proc censusLines(output: string): seq[Census] =
    ## The module's destroy lines in `output`, each with its census.
    const head = Module & " info: destroyed; lane workers still in a handler: "
    const sep = "; census "
    for line in output.splitLines:
      let at = line.find(head)
      if at < 0:
        continue
      let rest = line[at + head.len .. ^1]
      let cut = rest.find(sep)
      var c = Census(left: -1, counts: newJNull())
      if cut > 0:
        try:
          c.left = parseInt(rest[0 ..< cut])
          c.counts = parseJson(rest[cut + sep.len .. ^1])
        except CatchableError:
          discard
      result.add c

  proc countAt(n: JsonNode, point, key: string): int =
    n{point}{key}.getInt(0)

  proc keysOf(n: JsonNode, point: string): seq[string] =
    let o = n{point}
    if not o.isNil and o.kind == JObject:
      for k, _ in o.pairs:
        result.add k

  proc sumOf(n: JsonNode, point: string, prefix = ""): int =
    for k in n.keysOf(point):
      if k.startsWith(prefix):
        result += n.countAt(point, k)

  proc lanesHold(n: JsonNode, m: string, dispatched, left: int, wrong: var seq[string]) =
    ## Every dispatch of `m` entered the crate or was dropped at the close; with a lane
    ## worker still in a handler, a job queued behind it may be neither.
    let e = n.countAt("entered", m) + n.countAt("dropped", m)
    if (left == 0 and dispatched != e) or dispatched < e:
      wrong.add m & ": dispatched " & $dispatched & ", entered and dropped " & $e

  proc oneCensus(c: ChildEnd, wrong: var seq[string]): Census =
    let lines = censusLines(c.output)
    if lines.len != 1 or lines[0].left < 0 or lines[0].counts.kind != JObject:
      wrong.add $lines.len & " readable census lines, not one"
      return Census(left: -1, counts: newJObject())
    result = lines[0]
    for k in result.counts.keysOf("census"):
      wrong.add "census." & k
    for p in ["entered", "dropped"]:
      if result.counts.countAt(p, "?") != 0:
        wrong.add p & " an unknown method"

  proc report(wrong: seq[string], c: ChildEnd): bool =
    for w in wrong:
      checkpoint("census: " & w)
    if wrong.len > 0:
      checkpoint(c.output)
    wrong.len == 0

  const Methods = [
    "unlock_keystore", "lock_keystore", "unlock_keystore_auto", "remember_keystore_password",
    "register_membership", "get_membership_state", "get_memberships", "select_membership",
    "get_merkle_proof", "get_valid_roots", "generate_proof", "validate_proof",
    "get_epoch_quota", "get_registry_parameters",
  ]

  proc censusHolds(c: ChildEnd, calls: openArray[(string, int)] = []): bool =
    ## I1 for the child's one instance, and its arrivals are the case's own `calls`. By
    ## path nothing reaches lez and no event comes: the outbound and event counts are 0.
    var wrong: seq[string]
    let census = oneCensus(c, wrong)
    let n = census.counts
    var made = initCountTable[string]()
    for (m, k) in calls:
      made.inc(m, k)
    for m in n.keysOf("arrived"):
      if m notin Methods:
        wrong.add "arrived " & m
    for m in n.keysOf("entered"):
      if m notin Methods and m notin ["start", "stop"]:
        wrong.add "entered " & m
    for m in Methods:
      if n.countAt("arrived", m) != made[m]:
        wrong.add m & ": arrived " & $n.countAt("arrived", m) & ", the case made " & $made[m]
      let d = n.countAt("dispatched", m) + n.sumOf("refused", m & "/")
      if n.countAt("arrived", m) != d:
        wrong.add m & ": arrived " & $n.countAt("arrived", m) & ", dispatched and refused " & $d
      n.lanesHold(m, n.countAt("dispatched", m), census.left, wrong)
    for m in ["start", "stop"]:
      if n.countAt("entered", m) != 1:
        wrong.add m & " entered " & $n.countAt("entered", m) & " times"
    for p in [
      "posted_out", "refused_out", "sent", "not_sent", "send_failed", "event_posted",
      "event_dropped", "event_published", "event_unpublished",
    ]:
      if n.sumOf(p) != 0:
        wrong.add p & " " & $n.sumOf(p) & " by path"
    report(wrong, c)

  suite "rln_module by path (plan §8) [IMPL]":
    test "its name, its call surface as the contract's, and only the ABI exported":
      check run("identity").passed

    test "lifecycle: _init from the typed configuration, local reads, _destroy; every entry on a fresh thread":
      let c = run("lifecycle")
      check c.passed and
        c.censusHolds(
          {"lock_keystore": 1, "get_memberships": 1, "get_membership_state": 1}
        )

    test "Q3 (a): a result method's value is the crate's whole success envelope":
      let c = run("a result method's value is the crate's whole success envelope")
      check c.passed and c.censusHolds({"get_epoch_quota": 1})

    test "Q3 (a): typed failures, from a tstr reply's error object and a result envelope's error":
      let c = run("typed failures from local state")
      check c.passed and c.censusHolds({"get_membership_state": 2, "validate_proof": 1})

    test "the keystore: a locked store is typed; the auto-unlock secret in the state directory":
      let c = run("the keystore: locked, then unlocked again")
      check c.passed and
        c.censusHolds(
          {
            "lock_keystore": 1, "remember_keystore_password": 1, "unlock_keystore_auto": 1
          }
        )

    test "the keychain mapping: remember_keystore_password answers keychain_unavailable":
      let c = run("the keychain: remember_keystore_password's typed failure")
      check c.passed and c.censusHolds({"remember_keystore_password": 1})

    test "F8.7: a configuration without provision is invalid params":
      check run("F8.7: provision is required").passed

    test "Q7 (a): LOGOS_RLN_DISABLE_AUTO_UNLOCK in the environment, even empty, refuses the start":
      check run(
        "Q7 (a): the crate's switch in the environment refuses the start",
        {"LOGOS_RLN_DISABLE_AUTO_UNLOCK": "1"},
      ).passed
      check run(
        "Q7 (a): the crate's switch in the environment refuses the start",
        {"LOGOS_RLN_DISABLE_AUTO_UNLOCK": ""},
      ).passed

    test "a zero the crate would read as unset, or a blank registry id, is invalid params":
      check run("a configuration outside the module's rules is invalid params").passed

    test "a registry id the crate cannot read is invalid params, not skipped":
      check run("a registry id the crate cannot read fails _init").passed

    test "condition 9: no configuration (NULL, 0) is invalid params":
      check run("no configuration (NULL, 0)").passed

    test "no state directory: the start is refused":
      check run("no state directory").passed

    test "one instance per process: a second start is refused, the first goes on":
      let c = run("one instance per process")
      check c.passed and c.censusHolds({"lock_keystore": 1})

  removeDir(stateBase)
else:
  import unittest2

  suite "rln_module by path (plan §8) [IMPL]":
    test "[IMPL] the by-path harness is POSIX only":
      skip()
