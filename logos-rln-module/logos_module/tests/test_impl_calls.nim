## rln_module's implementation suite: `call` and `respond` (src/module/calls.nim; DECISIONS
## I191) [IMPL]. A call dispatches its method once, however it ends: a value, a refusal, an
## invocation failure, or a cancellation. The fake's `invoke` counts its dispatches and answers
## each from a script, and a dispatch the script does not expect answers something else, so a
## second dispatch shows as a wrong answer as well as a wrong count. Nothing here runs the crate.

import ./support/keychainguard

requireBuildUser()

import std/json
import unittest2
import pkg/chronos
import pkg/results
import logos_sdk_common/abi/cstatus
import logos_sdk_common/iface/outcome
import ../generated/rln_module_types
import ../src/module/[replies, calls]

type
  Dispatched = Result[Answer, InvocationFailure]

  Fake = ref object
    script: seq[Dispatched] ## each dispatch's answer, in order
    hold: bool ## the first dispatch waits until it is cancelled
    dispatched: seq[(string, string)] ## each dispatch's method and argument text

func value(text: string): Dispatched =
  Dispatched.ok(Answer.ok(text))

func refused(kind: FailureKind, message: string): Dispatched =
  Dispatched.ok(Answer.err(refusal(fcPermanent, kind, message)))

proc invoke(
    f: Fake, meth: string, args: string
): Future[Dispatched] {.async: (raises: []).} =
  ## rln_module's `invoke`, faked: no lane, no crate.
  f.dispatched.add((meth, args))
  let n = f.dispatched.len
  if f.hold and n == 1:
    try:
      await sleepAsync(30.seconds)
    except CancelledError:
      return Dispatched.err(failure(ecCancelled, meth & " was cancelled"))
  if n <= f.script.len:
    f.script[n - 1]
  else:
    refused(fkInternal, "dispatch " & $n & " was not expected")

proc lockKeystore(
    f: Fake
): Future[Result[RlnLockKeystoreResponse, InvocationFailure]] {.async: (raises: []).} =
  call(f, RlnLockKeystoreResponse, "lock_keystore", [])

proc validateProof(
    f: Fake, proof: string
): Future[Result[RlnValidateProofResponse, InvocationFailure]] {.async: (raises: []).} =
  call(f, RlnValidateProofResponse, "validate_proof", [%"r", %"i", %"s", %7, %proof])

var evaluated = 0

proc counted(): Dispatched =
  inc evaluated
  value("1")

suite "calls: one dispatch per call (I191) [IMPL]":
  test "a value: one dispatch, and its value":
    let f = Fake(script: @[value("""{"locked":true}""")])
    let r = waitFor lockKeystore(f)
    check f.dispatched == @[("lock_keystore", argsJson(newSeq[JsonNode]()))]
    check r.isOk
    check r.get.kind == RlnLockKeystoreResponseKind.Map_value
    check r.get.arm_Map_value.value == """{"locked":true}"""

  test "a refusal: one dispatch, and its typed failure":
    let f = Fake(script: @[refused(fkLocked, "the keystore is locked")])
    let r = waitFor lockKeystore(f)
    check f.dispatched.len == 1
    check r.isOk
    check r.get.kind == RlnLockKeystoreResponseKind.Map_failure
    let fl = r.get.arm_Map_failure.failure
    check fl.class.kind == RlnFailureClassKind.Permanent
    check fl.kind.kind == RlnFailureKindKind.Locked
    check fl.message == Opt.some("the keystore is locked")

  test "an invocation failure: one dispatch, and the failure itself":
    let f = Fake(script: @[Dispatched.err(failure(ecNotReady, "not running"))])
    let r = waitFor lockKeystore(f)
    check f.dispatched.len == 1
    check r.isErr
    check r.error.code == ecNotReady
    check r.error.message == Opt.some("not running")

  test "a cancelled call: one dispatch, answered CANCELLED":
    let f = Fake(hold: true)
    let fut = lockKeystore(f)
    check f.dispatched.len == 1
    check not fut.finished()
    waitFor fut.cancelAndWait()
    check fut.completed()
    let r = fut.value()
    check r.isErr
    check r.error.code == ecCancelled
    check f.dispatched.len == 1

  test "a second dispatch would answer a refusal: the call answers the first's value":
    let f = Fake(script: @[value("""{"valid":true}"""), refused(fkInternal, "dispatch 2")])
    let r = waitFor validateProof(f, "p")
    check f.dispatched == @[("validate_proof", argsJson([%"r", %"i", %"s", %7, %"p"]))]
    check r.isOk
    check r.get.kind == RlnValidateProofResponseKind.Map_value
    check r.get.arm_Map_value.value == """{"valid":true}"""

  test "respond evaluates its argument once":
    evaluated = 0
    let r = respond(RlnLockKeystoreResponse, counted())
    check evaluated == 1
    check r.isOk and r.get.kind == RlnLockKeystoreResponseKind.Map_value
