## rln_module's implementation suite: `_destroy` while the provisioning pass waits for funding
## (planning's case for N-5d.4) [IMPL]. It uses the scaffold suite's driver
## (tests/support/scaffolddriver.nim): the scaffold's C entry points, a post function, and a
## script standing in for lez_rln_module. The script is a stub of the chain: no registry and no
## transaction. The chain path is N-5d.7's. A process starts the crate once (G111), so this
## case has a process of its own.
##
## The crate's funding wait has no deadline. It sleeps in 5 s steps (ensure.rs TICK), which the
## crate's `stop()` cannot wake: `stop()` waits 200 ms for its workers and detaches the rest
## (worker.rs GRACE). So `_destroy` returns without the pass, and the pass ends by itself at its
## next step, when it sees the stop. The case shows:
## - `_destroy` returns within 1 s, with no lane worker left;
## - the pass's thread (`rln-warm`) ends within one step of it, and no thread of the crate's,
##   the scaffold's or the shim's (`rln-*`, `lcn-*`) is left;
## - nothing reaches lez after it: no outbound post, no `register_member` though the payer is
##   funded after the destroy, and no `provision` line from the crate (a balance read that
##   failed would log one).
##
## Loopback only: nothing leaves the process. The case takes about 15 s.

import ./support/keychainguard

requireBuildUser()

import std/[atomics, json, monotimes, os, posix, strutils, tempfiles, times]
import unittest2
import ./support/[scaffolddriver, threadnames]

proc ours(): seq[string] =
  ## The live threads of the crate, the scaffold and the shim.
  for name in threadNames():
    if name.startsWith("rln-") or name.startsWith("lcn-"):
      result.add name

suite "rln_module: _destroy while the pass waits for funding [IMPL]":
  let state = createTempDir("rln-destroy-", "")
  discard posix.chmod(state.cstring, Mode(0o700))
  let config = $(%*{
    "epoch_size_sec": 10,
    "provision": true,
    "rate_limit": RateLimit,
    "registries": [{"registry_id": Registry}],
  })

  test "the pass waits in awaiting_funding, on the crate's rln-warm thread":
    var s: cstring
    check lcnProviderInit(
      "", "", state.cstring, cast[pointer](testPost), addr posterToken,
      cast[pointer](onReply), cast[pointer](onEvent), cast[pointer](onOutbound),
      2, 4, 10_000, config.cstring, addr s,
    ) == 0
    if not s.isNil:
      lcnProviderStringFree(s)
    var step = ""
    let reached = pumpUntil(
      40_000,
      proc(): bool =
        let v = provisioning()
        if not v.isNil and v.kind == JObject:
          step = v{"step"}.getStr
        step == "awaiting_funding",
    )
    checkpoint step
    check reached
    check "rln-warm" in threadNames()
    check count("register_member") == 0

  test "_destroy returns within 1 s; the pass ends by itself within one step; nothing reaches lez after":
    # Destroy just after a balance read is answered: the pass then sleeps a whole step, so
    # no read of its own is in flight when the shim closes.
    let reads = count("get_native_balance")
    check pumpUntil(15_000, proc(): bool = count("get_native_balance") > reads)
    sleep(100)
    pump()
    let callsBefore = calls.len
    let postsBefore = postCount.load
    # The crate's standard error from here on, to a file.
    let errPath = state / "stderr.txt"
    let saved = dup(2)
    let fd = posix.open(errPath.cstring, O_WRONLY or O_CREAT or O_TRUNC, Mode(0o600))
    doAssert saved >= 0 and fd >= 0
    discard dup2(fd, 2)
    discard posix.close(fd)

    let t0 = getMonoTime()
    let left = lcnProviderShutdown(200)
    let destroyMs = (getMonoTime() - t0).inMilliseconds
    let atReturn = ours()
    funded = true # a balance read from here on would see the money
    var passMs, allMs = -1'i64
    while (getMonoTime() - t0).inMilliseconds < 8_000:
      pump()
      let live = ours()
      if passMs < 0 and "rln-warm" notin live:
        passMs = (getMonoTime() - t0).inMilliseconds
      if live.len == 0:
        allMs = (getMonoTime() - t0).inMilliseconds
        break
      sleep(20)
    sleep(500)
    pump()

    discard dup2(saved, 2)
    discard posix.close(saved)
    let err = readFile(errPath)
    echo "destroyed in ", destroyMs, " ms (lane workers left: ", left, ", threads then: ",
      atReturn, "); the pass's thread ended ", passMs, " ms and the last thread ", allMs,
      " ms after the destroy began"
    check destroyMs < 1_000
    check left == 0
    check passMs >= 0 and passMs <= 7_000
    check allMs >= 0
    check ours().len == 0
    check calls.len == callsBefore
    check postCount.load == postsBefore
    check count("register_member") == 0
    for line in err.splitLines:
      if line.startsWith("provision "):
        checkpoint line
        check false

  removeDir(state)
