## lez_rln_module's contract suite (plan §8; planning's harness ruling of 2026-11-26) [IMPL]:
## the library at `LEZ_RLN_LIBRARY`, loaded by path as the Runtime maps it and driven as a
## Module Host drives it, with core's `logos_sdk/testing/bypath` (T1) used as it is. Nothing of
## the module's or the kit's Nim procedures is linked: the library under test is that one
## parameter, with the contract it ships (`LEZ_RLN_CONTRACT`). The generated types only encode
## requests and decode responses.
##
## The library is the one linked with the crate's no-wallet `wallet_ffi` stub, so the crate's
## wallet never opens and stays `pending` (wallet.rs `open_with_retry`), and a chain read would
## wait the crate's 30 s for it. The cases use what answers without a wallet:
## `wallet_status`, `use_network`, `get_fee_state` (the sequencer read directly, from a fake
## sequencer on loopback, fee_state.rs) and the crate's immediate refusals. Every case runs in
## a child (`childCase`), one instance lifetime per process, its state directory 0700.

when defined(posix):
  import std/[json, monotimes, net, os, posix, strutils, tables, tempfiles, times]
  import unittest2
  import results
  import logos_sdk_common/cbor
  import logos_sdk_common/commitment
  import logos_sdk_common/iface/[accept, payload, provider]
  import logos_sdk_common/contracts/rc_types
  import logos_sdk_common/abi/types
  import logos_sdk_common/base/entrymarks
  import logos_sdk_common/testing/[bypath, freshthread, kitruntime]
  import ../generated/[lez_rln_module_types, lez_rln_module_configuration_types]

  const
    libraryVar = "LEZ_RLN_LIBRARY"
    contractVar = "LEZ_RLN_CONTRACT"
    stateVar = "LEZ_RLN_TEST_STATE"
    Module = "lez_rln_module"

  proc lib(): Library =
    load(getEnv(libraryVar), Module)

  proc stateDirFor(name: string): string =
    ## A state directory of the child's own, 0700 (condition 9).
    result = getEnv(stateVar) / name
    createDir(result)
    doAssert posix.chmod(result.cstring, Mode(0o700)) == 0

  proc modeOf(path: string): int =
    var st: Stat
    doAssert posix.lstat(path.cstring, st) == 0, path
    int(st.st_mode) and 0o777

  proc configurationInput(value: seq[byte]): seq[byte] =
    ## One `configuration_input` of `value` (CONFIG §6), as a Runtime delivers it: the schema
    ## commitment recomputed from the configuration schema the package ships beside the
    ## contract (pins as data).
    let document =
      readFile(getEnv(contractVar).parentDir / "lez_rln_module_configuration.cddl")
    let m = acceptContractSet(document).get.primary.model
    let commitment = LogosNSModuleConfigurationSchemaCommitment(
      schema_root: @(schemaRoot(m)),
      schema_subtree_root: @(declarationRoot(m, m.find("lez_rln.configuration").get)),
    )
    encode(
      LogosNSModuleConfigurationConfigurationInput(
        schema_commitment: commitment, value: value, value_revision: 1
      )
    ).get

  let infoLog = Opt.some(
    LezRlnConfigLog(
      level: Opt.some(LezRlnConfigLogLevel(kind: LezRlnConfigLogLevelKind.Info))
    )
  ) ## the destroy line, with its census, is written at info

  proc configuration(url = Opt.none(string), network = Opt.none(string)): seq[byte] =
    configurationInput(
      encode(LezRlnConfiguration(sequencer_url: url, network: network, log: infoLog)).get
    )

  proc describe(f: AbiFailure): string

  proc started(l: Library, dir: string, config: seq[byte]): Instance =
    let s = l.start(input(stateDir = cstring(dir), configuration = config))
    need(s.isOk, "init failed: " & (if s.isErr: describe(s.error) else: ""))
    s.get

  proc describe(f: AbiFailure): string =
    $f.code & " " & f.message.get("") & " " & f.reason

  type Destroying = object
    lib: ptr Library
    context: ptr LogosModuleContext

  proc destroyOn(arg: pointer) {.cdecl, lcnNoNimHeap: "unpacks its arguments".} =
    ## `_MODULE_destroy` on a fresh thread, as bypath's `stop` calls it, without its drain.
    let a = cast[ptr Destroying](arg)
    a.lib.destroy(a.context)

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
    need(r.get.kind == typeof(r.get.kind).Map_value, $R & ": not a value")
    r.get.arm_Map_value.value

  template failureOf(R: typedesc, o: bypath.Outcome): LezRlnFailure =
    let r = R.decode(o.response)
    need(r.isOk, "undecodable " & $R)
    need(r.get.kind == typeof(r.get.kind).Map_failure, $R & ": not a failure")
    r.get.arm_Map_failure.failure

  # A fake sequencer on loopback: every POST answered with one body.
  type ServeArgs = tuple[fd: int, body: string]

  var
    serverThread: Thread[ServeArgs]
    listeners: seq[Socket] ## kept open for the child's life

  proc serve(a: ServeArgs) {.thread.} =
    let server = newSocket(
      SocketHandle(a.fd), Domain.AF_INET, SockType.SOCK_STREAM, Protocol.IPPROTO_TCP
    )
    while true:
      var client: Socket
      try:
        server.accept(client)
        var req = ""
        while "\r\n\r\n" notin req:
          let c = client.recv(1)
          if c.len == 0:
            break
          req.add c
        var n = 0
        for line in req.splitLines:
          if line.toLowerAscii.startsWith("content-length:"):
            n = parseInt(line.split(':')[1].strip)
        if n > 0:
          discard client.recv(n)
        client.send(
          "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: " &
            $a.body.len & "\r\nConnection: close\r\n\r\n" & a.body
        )
        client.close()
      except CatchableError:
        discard

  proc listener(): (Socket, string) =
    let s = newSocket()
    s.bindAddr(Port(0), "127.0.0.1")
    s.listen(8)
    listeners.add s
    (s, "http://127.0.0.1:" & $int(s.getLocalAddr()[1]))

  proc fakeSequencer(body: string): string =
    ## The URL of a sequencer that answers every request with `body`.
    let (s, url) = listener()
    createThread(serverThread, serve, (int(s.getFd), body))
    url

  proc silentSequencer(): string =
    ## The URL of a sequencer that takes the connection and never answers.
    listener()[1]

  proc rpcResult(answer: JsonNode): string =
    $(%*{"jsonrpc": "2.0", "id": 1, "result": answer})

  let feeRequest = encode(LezRlnGetFeeStateRequest()).get
  let statusRequest = encode(LezRlnWalletStatusRequest()).get

  proc registration(commitment: string): seq[byte] =
    ## A registration of `commitment` in one registry, paying from the module's own payer (empty
    ## `payer_account_id`: since v6.3.2 a foreign payer is refused immediately as unauthorized_payer).
    encode(
      LezRlnRegisterMemberRequest(
        config_account_id: repeat("aa", 32),
        payer_account_id: "",
        id_commitment_hex: commitment,
        rate_limit: 1,
      )
    ).get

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
      "lcn_provider_counts", "lcn_shim_shutdown", "lcn_kit_post",
      "liblogos_lez_rln_moduleNimMain",
    ]:
      need(l.handle.symAddr(cstring(hidden)) == nil, hidden & " is exported")

  childCase "lifecycle":
    let url = fakeSequencer(rpcResult(%*{"base_fee_exec": "7", "block_id": 3}))
    var m = started(lib(), stateDirFor("lifecycle"), configuration(Opt.some(url)))
    need(m.surface == viaDeferred)
    let s = m.call("wallet_status", statusRequest)
    conforms("wallet_status", s)
    let doc = parseJson(valueOf(LezRlnWalletStatusResponse, s))
    need(doc["state"].getStr == "pending" and not doc["ready"].getBool, $doc)
    m.stop()
    # init, the call and destroy (condition 8)
    need(m.threads.len == 3 and m.threads.freshAndDistinct, $m.threads)

  childCase "a value: get_fee_state's result, unchanged":
    let url = fakeSequencer(
      rpcResult(%*{"base_fee_exec": "7", "base_fee_stor": "1", "block_id": 3})
    )
    var m = started(lib(), stateDirFor("fee"), configuration(Opt.some(url)))
    let o = m.call("get_fee_state", feeRequest)
    conforms("get_fee_state", o)
    let v = valueOf(LezRlnGetFeeStateResponse, o)
    need(v == """{"base_fee_exec":"7","base_fee_stor":"1","block_id":3}""", v)
    m.stop()

  childCase "too-large: a value past its bound":
    let url = fakeSequencer(rpcResult(%*{"pad": repeat("x", 20_000)}))
    var m = started(lib(), stateDirFor("big"), configuration(Opt.some(url)))
    let o = m.call("get_fee_state", feeRequest)
    conforms("get_fee_state", o)
    let f = failureOf(LezRlnGetFeeStateResponse, o)
    need(f.code.kind == LezRlnFailureCodeKind.Too_large, $f.code.kind)
    need(f.detail == Opt.some("20010 bytes"), $f.detail)
    m.stop()

  childCase "failed: the crate's empty reply":
    let url = fakeSequencer(
      $(
        %*{
          "jsonrpc": "2.0",
          "id": 1,
          "error": {"code": -32601, "message": "Method not found"},
        }
      )
    )
    var m = started(lib(), stateDirFor("rpcerror"), configuration(Opt.some(url)))
    let o = m.call("get_fee_state", feeRequest)
    conforms("get_fee_state", o)
    let f = failureOf(LezRlnGetFeeStateResponse, o)
    need(f.code.kind == LezRlnFailureCodeKind.Failed and f.detail.isNone, $f.code.kind)
    # register_member refuses a commitment that is not hex before it needs the wallet.
    let r = m.call(
      "register_member",
      encode(
        LezRlnRegisterMemberRequest(
          config_account_id: "",
          payer_account_id: "",
          id_commitment_hex: "zz",
          rate_limit: 1,
        )
      ).get,
    )
    conforms("register_member", r)
    let rf = failureOf(LezRlnRegisterMemberResponse, r)
    need(rf.code.kind == LezRlnFailureCodeKind.Failed, $rf.code.kind)
    # Since v6.3.2, a foreign payer_account_id is refused immediately with unauthorized_payer.
    let fp = m.call(
      "register_member",
      encode(
        LezRlnRegisterMemberRequest(
          config_account_id: repeat("aa", 32),
          payer_account_id: repeat("bb", 32),
          id_commitment_hex: repeat("01", 32),
          rate_limit: 1,
        )
      ).get,
    )
    conforms("register_member", fp)
    let fpf = failureOf(LezRlnRegisterMemberResponse, fp)
    need(
      fpf.code.kind == LezRlnFailureCodeKind.Failed and
        fpf.detail.isSome and fpf.detail.get.startsWith("unauthorized_payer:"),
      $fpf,
    )
    m.stop()

  childCase "a request outside the contract never reaches the crate":
    var m =
      started(lib(), stateDirFor("params"), configuration(Opt.some(silentSequencer())))
    # leaf_indices_json is `tstr .size (2..65536)`; the generated encoder refuses "", so the
    # request is written by hand, its keys in deterministic order.
    let bad = encodeCbor(
      cborMap(
        @[(cbor("config_account_id"), cbor("")), (cbor("leaf_indices_json"), cbor(""))]
      )
    )
    let o = m.call("get_merkle_proofs", bad)
    need(o.code == ecInvalidParams, $o.code)
    m.stop()

  childCase "use_network answers in its value, without the chain":
    var m =
      started(lib(), stateDirFor("network"), configuration(Opt.some(silentSequencer())))
    let o = m.call("use_network", encode(LezRlnUseNetworkRequest(reference: "")).get)
    conforms("use_network", o)
    let doc = parseJson(valueOf(LezRlnUseNetworkResponse, o))
    need(doc.hasKey("accepted") and doc["accepted"].kind == JBool, $doc)
    m.stop()

  childCase "a cancelled call, then destroy with the crate's handler still blocked":
    var m =
      started(lib(), stateDirFor("cancel"), configuration(Opt.some(silentSequencer())))
    let fi = m.submit("get_fee_state", feeRequest)
    sleep(300)
    discard m.cancel(fi)
    let o = m.settle(fi)
    need(o.code == ecCancelled, $o.code & " " & o.message)
    need(fi.exactlyOnce)
    let t0 = getMonoTime()
    m.stop()
    let took = (getMonoTime() - t0).inMilliseconds
    need(took < 2_000, $took & " ms")
    echo "destroyed in ", took, " ms"

  childCase "one payer: a registration in flight, one waiting, both cancelled, then destroy":
    # [G652, G655] The first is on its lane, blocked reading its registry (no wallet, a
    # silent sequencer); the second waits for its turn, holding no thread, so wallet_status
    # still answers. Cancelled, both answer CANCELLED; the queue's task still owns the
    # first's send, and destroy cancels and awaits it. Under the strict kit
    # (`-d:lcnKitStrictDestroy`, G438) a descriptor left registered with the module thread's
    # dispatcher aborts the destroy. The kit does not see tasks or timers:
    # test_impl_payers checks that `stop` leaves no task (`tasksLeft`).
    var m =
      started(lib(), stateDirFor("payers"), configuration(Opt.some(silentSequencer())))
    let first = m.submit("register_member", registration(repeat("01", 32)))
    sleep(300)
    let second = m.submit("register_member", registration(repeat("02", 32)))
    sleep(300)
    let s = m.call("wallet_status", statusRequest)
    conforms("wallet_status", s)
    for fi in [second, first]:
      discard m.cancel(fi)
      let o = m.settle(fi)
      need(o.code == ecCancelled, $o.code & " " & o.message)
      need(fi.exactlyOnce)
    let t0 = getMonoTime()
    m.stop()
    let took = (getMonoTime() - t0).inMilliseconds
    need(took < 2_000, $took & " ms")
    echo "destroyed in ", took, " ms"

  childCase "one payer: destroy over a waiter still parked, nothing of it dispatched":
    # [G338 as amended, G652, G655] This case alone departs from bypath as it is: it calls
    # `_MODULE_destroy` itself, on a fresh thread. bypath's `stop` drains first, as a Module
    # Host does. Before destroy a conforming Runtime requests cancellation or applies its drain
    # policy (INTERFACE l.2114); ours requests cancellation (G338), so through logosd a parked
    # waiter leaves CANCELLED, as the case above shows. This case is a Runtime that destroys
    # with the waiter outstanding. Here the kit's teardown meets the queue. The first
    # registration, its caller cancelled, is on its lane, blocked reading its registry. The
    # second still waits for its turn, its 150 s bound set. Destroy cancels that handler and
    # completes it NOT_READY, inside the kit's 2 s (UnwindMs). Under the strict kit a
    # descriptor left registered aborts the destroy. The stub wallet counts no sends (it never
    # opens, so no send reaches it for either registration). So "nothing of it dispatched" is
    # read from the module's destroy line instead, which counts the lane workers still in a
    # handler: one, the first's. A second dispatched would be a second worker.
    var m =
      started(lib(), stateDirFor("parked"), configuration(Opt.some(silentSequencer())))
    let first = m.submit("register_member", registration(repeat("01", 32)))
    sleep(300)
    let second = m.submit("register_member", registration(repeat("02", 32)))
    sleep(300)
    conforms("wallet_status", m.call("wallet_status", statusRequest))
    discard m.cancel(first)
    let o1 = m.settle(first)
    need(o1.code == ecCancelled, $o1.code & " " & o1.message)
    need(not second.quiet, "the second registration ended before the destroy")
    # The module's destroy line goes to standard error: it is read from a file.
    let logPath = getEnv(stateVar) / "parked-destroy.log"
    let saved = dup(2)
    let fd = posix.open(logPath.cstring, O_WRONLY or O_CREAT or O_TRUNC, Mode(0o600))
    need(saved >= 0 and fd >= 0, "standard error could not be redirected")
    discard dup2(fd, 2)
    discard posix.close(fd)
    var d = Destroying(lib: addr m.lib, context: m.context)
    let t0 = getMonoTime()
    discard onFreshThread(destroyOn, addr d)
    let took = (getMonoTime() - t0).inMilliseconds
    m.context = nil
    discard dup2(saved, 2)
    discard posix.close(saved)
    let o2 = m.settle(second)
    need(o2.code == ecNotReady, $o2.code & " " & o2.message)
    need("the module was destroyed" in o2.message, o2.message)
    need(second.exactlyOnce)
    need(took < 2_000, $took & " ms")
    let logged = readFile(logPath)
    need("lane workers still in a handler: 1" in logged, logged)
    # For the parent's census check: the destroy line, on the child's standard error.
    stderr.write(logged)
    echo "destroyed over a parked waiter in ", took, " ms"

  childCase "L11: the crate's environment refuses the start":
    let dir = stateDirFor("env")
    let c = configuration(Opt.some(silentSequencer()))
    let s = lib().start(input(stateDir = cstring(dir), configuration = c))
    need(s.isErr and s.error.code == ecModule, "started")
    need("LEZ_RLN_PAYER_KEY" in s.error.message.get(""), s.error.message.get(""))

  childCase "a configuration outside the module's rules is invalid params":
    let l = lib()
    for (config, why) in [
      (configuration(Opt.some("ftp://127.0.0.1:1")), "a sequencer_url not http(s)"),
      (configuration(network = Opt.some("devnet")), "network without sequencer_url"),
      (
        configuration(Opt.some("http://127.0.0.1:1"), Opt.some("Dev Net")),
        "a bad network",
      ),
    ]:
      var c = config
      let dir = stateDirFor("invalid")
      let s = l.start(input(stateDir = cstring(dir), configuration = c))
      need(s.isErr and s.error.code == ecInvalidParams, why)

  childCase "a home is never re-pointed":
    let dir = stateDirFor("repoint")
    createDir(dir / "wallet-home")
    writeFile(
      dir / "wallet-home" / "wallet_config.json",
      $(%*{"sequencer_addr": "http://127.0.0.1:1"}),
    )
    let before = readFile(dir / "wallet-home" / "wallet_config.json")
    let c = configuration(Opt.some(silentSequencer()))
    let s = lib().start(input(stateDir = cstring(dir), configuration = c))
    need(s.isErr and s.error.code == ecModule, "started")
    need("never re-pointed" in s.error.message.get(""), s.error.message.get(""))
    # Refused, not rewritten: the home still names its own sequencer.
    need(
      readFile(dir / "wallet-home" / "wallet_config.json") == before,
      "the home's config was rewritten",
    )

  childCase "L15: the home 0700, its files 0600":
    let dir = stateDirFor("modes")
    createDir(dir / "wallet-home")
    writeFile(dir / "wallet-home" / "storage.json", "{}")
    doAssert posix.chmod((dir / "wallet-home").cstring, Mode(0o755)) == 0
    doAssert posix.chmod((dir / "wallet-home" / "storage.json").cstring, Mode(0o644)) ==
      0
    var m = started(
      lib(), dir, configuration(Opt.some(silentSequencer()), Opt.some("devnet"))
    )
    need(modeOf(dir / "wallet-home") == 0o700)
    for f in ["wallet_config.json", "network.json", "storage.json"]:
      need(
        modeOf(dir / "wallet-home" / f) == 0o600,
        f & ": " & $modeOf(dir / "wallet-home" / f),
      )
    m.stop()

  childCase "no configuration (NULL, 0)":
    # The module declares a configuration, so the kit refuses an init without one.
    let dir = stateDirFor("null")
    let s = lib().start(input(stateDir = cstring(dir)))
    need(s.isErr and s.error.code == ecInvalidParams, "started")

  childCase "an empty configuration":
    var m = started(lib(), stateDirFor("unconfigured"), configuration())
    let s = m.call("wallet_status", statusRequest)
    conforms("wallet_status", s)
    let doc = parseJson(valueOf(LezRlnWalletStatusResponse, s))
    need(doc["state"].getStr == "pending", $doc)
    need(
      not fileExists(stateDirFor("unconfigured") / "wallet-home" / "wallet_config.json")
    )
    m.stop()

  childCase "no state directory":
    let c = configuration()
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
    var m = started(l, stateDirFor("first"), configuration(Opt.some(silentSequencer())))
    let dir = stateDirFor("second")
    let c = configuration(Opt.some(silentSequencer()))
    let second = l.start(input(stateDir = cstring(dir), configuration = c))
    need(second.isErr and second.error.code == ecModule, "a second instance started")
    let s = m.call("wallet_status", statusRequest)
    conforms("wallet_status", s)
    m.stop()

  if caseName().len > 0:
    failCase("no case is named " & caseName())

  # The parent -----------------------------------------------------------------------------

  doAssert getEnv(libraryVar).len > 0, libraryVar & " names the library under test"
  doAssert fileExists(getEnv(contractVar)), contractVar & " names its contract"
  # Which library ran, from G438's marker (joined, so this source never holds it).
  echo "the library under test: ",
    if ("LCN_KIT_STRICT_" & "DESTROY_BUILD") in readFile(getEnv(libraryVar)):
      "the strict-destroy build"
    else:
      "a deployment build"
  let stateBase = createTempDir("lcn-lez-rln-", "")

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
    "get_valid_roots", "get_merkle_proofs", "register_member", "get_native_balance",
    "get_membership", "get_registry_bounds", "wallet_status", "use_network",
    "get_fee_state", "check_registry",
  ]

  proc censusHolds(c: ChildEnd, calls: openArray[(string, int)] = []): bool =
    ## I4 for the child's one instance, and its arrivals are the case's own `calls`.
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
      if m notin Methods:
        wrong.add "entered " & m
    for m in Methods:
      if n.countAt("arrived", m) != made[m]:
        wrong.add m & ": arrived " & $n.countAt("arrived", m) & ", the case made " & $made[m]
      if m != "register_member":
        let d = n.countAt("dispatched", m & "/handler") + n.sumOf("refused", m & "/handler/")
        if n.countAt("arrived", m) != d:
          wrong.add m & ": arrived " & $n.countAt("arrived", m) & ", dispatched and refused " & $d
      n.lanesHold(m, n.sumOf("dispatched", m & "/"), census.left, wrong)
    # register_member: every call taken by the queue, every caller and waiter ended once.
    let q = n.sumOf("queue")
    if n.countAt("arrived", "register_member") != q:
      wrong.add "register_member: arrived " & $n.countAt("arrived", "register_member") &
        ", the queue took " & $q
    let callers = n.countAt("queue", "new") + n.countAt("queue", "joined_sending") +
      n.countAt("queue", "joined_waiting")
    if n.sumOf("caller") != callers:
      wrong.add "the queue's callers: " & $callers & ", ended " & $n.sumOf("caller")
    if n.sumOf("waiter") != n.countAt("queue", "new"):
      wrong.add "the queue's waiters: " & $n.countAt("queue", "new") & ", ended " &
        $n.sumOf("waiter")
    let sends = n.countAt("dispatched", "register_member/queue_send") +
      n.sumOf("refused", "register_member/queue_send/")
    if n.countAt("waiter", "send") != sends:
      wrong.add "the queue's sends: " & $n.countAt("waiter", "send") & ", dispatched and refused " &
        $sends
    if n.countAt("dispatched", "register_member/handler") != 0:
      wrong.add "register_member dispatched by its handler"
    report(wrong, c)

  suite "lez_rln_module by path (plan §8) [IMPL]":
    test "its name, its call surface as the contract's, and only the ABI exported":
      check run("identity").passed

    test "lifecycle: _init from the typed configuration, wallet_status pending without a wallet, _destroy; every entry on a fresh thread":
      let c = run("lifecycle")
      check c.passed and c.censusHolds({"wallet_status": 1})

    test "a value: the crate's text, unchanged and checked against the contract":
      let c = run("a value: get_fee_state's result, unchanged")
      check c.passed and c.censusHolds({"get_fee_state": 1})

    test "condition 1: a value past its method's bound answers too-large":
      let c = run("too-large: a value past its bound")
      check c.passed and c.censusHolds({"get_fee_state": 1})

    test "condition 3: the crate's empty reply answers failed":
      let c = run("failed: the crate's empty reply")
      check c.passed and c.censusHolds({"get_fee_state": 1, "register_member": 2})

    test "a request outside the contract is invalid params":
      let c = run("a request outside the contract never reaches the crate")
      check c.passed and c.censusHolds()

    test "use_network answers in its value":
      let c = run("use_network answers in its value, without the chain")
      check c.passed and c.censusHolds({"use_network": 1})

    test "a cancelled call, and destroy within its bound with the crate's handler still blocked":
      let c =
        run("a cancelled call, then destroy with the crate's handler still blocked")
      check c.passed and "destroyed in " in c.output
      check c.censusHolds({"get_fee_state": 1})

    test "G652, G655: one payer's registration in flight and another waiting, both cancelled, then destroy within its bound":
      let c = run(
        "one payer: a registration in flight, one waiting, both cancelled, then destroy"
      )
      check c.passed and "destroyed in " in c.output
      check c.censusHolds({"register_member": 2, "wallet_status": 1})
      let n = censusLines(c.output)[0].counts
      # One send, the first's; the second left the queue unsent.
      check n.countAt("waiter", "send") == 1 and n.countAt("waiter", "gone") == 1
      check n.countAt("caller", "cancelled_sending") == 1
      check n.countAt("caller", "cancelled_waiting") == 1

    test "G338, G652, G655: destroy over a registration still waiting for its turn: NOT_READY, nothing of it dispatched":
      let c =
        run("one payer: destroy over a waiter still parked, nothing of it dispatched")
      check c.passed and "destroyed over a parked waiter in " in c.output
      check c.censusHolds({"register_member": 2, "wallet_status": 1})
      let n = censusLines(c.output)[0].counts
      # Nothing of the second dispatched: one send, one entry into the crate.
      check n.countAt("waiter", "send") == 1 and n.countAt("entered", "register_member") == 1

    test "L11: a crate variable in the environment refuses the start":
      check run(
        "L11: the crate's environment refuses the start", {"LEZ_RLN_PAYER_KEY": "x"}
      ).passed

    test "a configuration outside the module's rules is invalid params":
      check run("a configuration outside the module's rules is invalid params").passed

    test "a home bound to another sequencer is never re-pointed":
      check run("a home is never re-pointed").passed

    test "L15: the wallet home 0700 and its files 0600, loose ones tightened":
      let c = run("L15: the home 0700, its files 0600")
      check c.passed and c.censusHolds()

    test "condition 9: no configuration (NULL, 0) is invalid params":
      check run("no configuration (NULL, 0)").passed

    test "an empty configuration: the start, an unconfigured home, and wallet_status answers":
      let c = run("an empty configuration")
      check c.passed and c.censusHolds({"wallet_status": 1})

    test "no state directory: the start is refused":
      check run("no state directory").passed

    test "one instance per process: a second start is refused, the first goes on":
      let c = run("one instance per process")
      check c.passed and c.censusHolds({"wallet_status": 1})

  removeDir(stateBase)
else:
  import unittest2

  suite "lez_rln_module by path (plan §8) [IMPL]":
    test "[IMPL] the by-path harness is POSIX only":
      skip()
