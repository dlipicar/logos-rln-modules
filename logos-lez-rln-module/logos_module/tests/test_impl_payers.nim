## lez_rln_module's implementation suite: registrations, one in flight at a time
## (src/module/payers.nim; planning's ruling (a) with Fable's changes, DECISIONS G652-G655)
## [IMPL].
##
## The queue alone, over a fake chain: `send` records the call and answers after `delay` as
## the crate does (the same `pending` text for the same commitment, so a repeat is the crate's
## shared in-flight reply, and only the first is submitted), `landed` answers from
## `onChain`. The timings are short and the
## checks leave wide margins either side of each bound, so a loaded builder does not turn a
## bound into a race.

import std/[json, strutils, tables]
import unittest2
import pkg/[chronos, results]
import ../src/module/[payers, replies]

const
  # base58.rs:91-92 at d9f8b3d5: the crate's own vector, from a live deployment descriptor.
  PayerB58 = "FqNyaKjaeUxjMxJszC88Z6SUUL8pxBgN6qRHC4ZsJjgn"
  PayerHex = "dc6857ef4236ef416fb6357c1f9988a7c7558b07492d7284c411b3864a1fccf3"
  OtherPayer = "ee" & repeat("00", 31)
  Config = repeat("aa", 32)
  Short = Timing(
    waitBound: 400.milliseconds,
    holdBound: 1600.milliseconds,
    pollEvery: 50.milliseconds,
    maxWaiters: 2,
  ) ## for the cases about the two bounds
  Roomy = Timing(
    waitBound: 4.seconds,
    holdBound: 8.seconds,
    pollEvery: 50.milliseconds,
    maxWaiters: 2,
  ) ## for the others: no bound is near
  Late = Timing(
    waitBound: 4.seconds,
    holdBound: 600.milliseconds,
    pollEvery: 50.milliseconds,
    maxWaiters: 2,
  ) ## for a hold that ends by time while a waiter is well inside its bound

type Fake = ref object
  delay: Duration ## how long a send is out
  sent: seq[RegisterCall] ## every dispatch, in order
  submitted: seq[string] ## the commitments the crate submitted: a repeat shares its reply
  answers: Table[string, SendOutcome] ## by commitment; default: `pending`, sent
  onChain: seq[string] ## commitments whose membership has landed
  polls: int

func commitment(n: int): string =
  toHex(n, 64).toLowerAscii

proc pendingOf(c: string): SendOutcome =
  let text = """{"leaf_index":0,"pending":true,"tx_result":"""" & c & "\"}"
  SendOutcome(answer: Answer.ok(text), sent: snSent, reply: $(%text))

proc outcomeOf(crateText: string): SendOutcome =
  ## The crate's text as the module reads it (src/lez_rln_module.nim, `registrationsOf`).
  let r = Reply(status: rsReply, text: $(%crateText))
  SendOutcome(answer: answerOf("register_member", r), sent: sentOf(r), reply: r.text)

proc erroredOf(): SendOutcome =
  ## The crate's reply to a send the wallet failed (lib.rs:1005-1021, wallet.rs:1355-1365).
  let r = %*{"error": "wallet_ffi error 7", "success": false, "tx_hash": ""}
  outcomeOf($(%*{"leaf_index": 0, "tx_result": $r, "pending": true}))

proc queue(f: Fake, timing = Short): Registrations =
  let send = proc(call: RegisterCall): Future[SendOutcome] {.async: (raises: []).} =
    f.sent.add call
    try:
      await sleepAsync(f.delay)
    except CancelledError:
      return SendOutcome(answer: Answer.err(refusal(fkStopping)), cancelled: true)
    let o = f.answers.getOrDefault(call.commitment, pendingOf(call.commitment))
    if o.sent != snNothing and call.commitment notin f.submitted:
      f.submitted.add call.commitment
    o
  let landed = proc(config, c: string): Future[bool] {.async: (raises: []).} =
    inc f.polls
    return c in f.onChain
  Registrations.new(send, landed, timing)

proc fake(delay = 20.milliseconds): Fake =
  Fake(delay: delay)

func call(c: string, payer = PayerHex, config = Config): RegisterCall =
  RegisterCall(config: config, payer: payer, commitment: c, rateLimit: 1)

proc pause(ms: int) =
  waitFor sleepAsync(ms.milliseconds)

proc outcome(f: Future[SendOutcome].Raising([CancelledError])): SendOutcome =
  doAssert f.completed(), "the call has not ended"
  f.value()

let key = accountKey(PayerHex)

suite "lez_rln_module registrations, one in flight at a time (G652-G655) [IMPL]":
  test "keys: hex with or without 0x in any case, base58 and blanks reach one account":
    check key == PayerHex
    check accountKey("0X" & PayerHex.toUpperAscii) == key
    check accountKey("  0x" & PayerHex & " ") == key
    check accountKey(PayerB58) == key
    check accountKey(" " & PayerB58 & "\t") == key
    # base58.rs's leading-zero case: 31 zero bytes, then 7.
    check accountKey(repeat("1", 31) & "8") == repeat("00", 31) & "07"
    # The crate's own refusals: outside the alphabet, or more than 32 bytes.
    for bad in ["0", "O", "I", "l"]:
      check accountKey(bad & PayerB58[1 .. ^1]) == ""
    check accountKey(repeat("z", 50)) == ""
    check commitmentKey("0x" & commitment(5).toUpperAscii) == commitment(5)

  test "one registration: sent once, its answer returned, the payer then held":
    let f = fake()
    let q = f.queue(Roomy)
    let a = waitFor q.register(call(commitment(1)))
    check a.answer == pendingOf(commitment(1)).answer
    check f.sent.len == 1 and q.held()
    waitFor q.stop()

  test "1: a waiter is answered failed at the bound, and nothing of it is dispatched":
    let f = fake()
    let q = f.queue()
    discard waitFor q.register(call(commitment(1)))
    let began = Moment.now()
    let b = q.register(call(commitment(2)))
    pause(200)
    check not b.finished() and q.waiting() == 1
    let o = waitFor b
    let waited = Moment.now() - began
    check waited >= 400.milliseconds and waited < 1000.milliseconds
    check o.answer.isErr and o.answer.error.kind == fkFailed and o.sent == snNothing
    check "nothing was sent" in o.answer.error.detail
    check "not confirmed" in o.answer.error.detail
    check f.sent.len == 1 and q.waiting() == 0
    waitFor q.stop()

  test "2: the bound never frees the payer: held past it, freed at the hold's end":
    let f = fake()
    let q = f.queue()
    discard waitFor q.register(call(commitment(1)))
    let b = q.register(call(commitment(2)))
    discard waitFor b # failed at 400 ms
    pause(200) # 600 ms after the send
    check q.held() and f.polls > 0
    let c = q.register(call(commitment(3)))
    pause(100)
    check not c.finished() and f.sent.len == 1
    discard waitFor c # failed at about 1000 ms: the hold ends at about 1600 ms
    check f.sent.len == 1
    pause(900) # about 1900 ms
    check not q.held()
    discard waitFor q.register(call(commitment(4)))
    check f.sent.len == 2 and f.sent[1].commitment == commitment(4)
    waitFor q.stop()

  test "2: the registration landing frees the payer, and the waiter is sent then":
    let f = fake()
    let q = f.queue(Roomy)
    discard waitFor q.register(call(commitment(1)))
    let b = q.register(call(commitment(2)))
    pause(100)
    check not b.finished() and f.sent.len == 1
    f.onChain.add commitment(1)
    let o = waitFor b
    check o.answer == pendingOf(commitment(2)).answer
    check f.sent.len == 2 and q.held()
    waitFor q.stop()

  test "2: a hold that ends by time with a waiter in line: the waiter is sent then":
    # [G652] Nothing lands, so only the hold's end frees the payer (payers.nim's release
    # by time falls through to the dispatch). The waiter is still inside its bound then.
    let f = fake()
    let q = f.queue(Late)
    discard waitFor q.register(call(commitment(1)))
    let began = Moment.now()
    let b = q.register(call(commitment(2)))
    pause(200)
    check not b.finished() and f.sent.len == 1 and q.held()
    let o = waitFor b
    let waited = Moment.now() - began
    check waited >= 400.milliseconds and waited < 2500.milliseconds
    check o.answer == pendingOf(commitment(2)).answer and o.sent == snSent
    check f.sent.len == 2 and f.sent[1].commitment == commitment(2)
    check q.held() and f.polls > 0
    waitFor q.stop()

  test "nothing sent frees the payer at once: a refusal, already_registered":
    let f = fake()
    f.answers[commitment(1)] = SendOutcome(
      answer: Answer.err(refusal(fkInsufficientBalance, "x")), sent: snNothing
    )
    f.answers[commitment(2)] = SendOutcome(
      answer: Answer.ok("""{"leaf_index":3,"already_registered":true}"""), sent: snNothing
    )
    let q = f.queue(Roomy)
    let a = waitFor q.register(call(commitment(1)))
    check a.answer.isErr and a.answer.error.kind == fkInsufficientBalance
    check not q.held()
    let b = waitFor q.register(call(commitment(2)))
    check b.answer.isOk and not q.held()
    discard waitFor q.register(call(commitment(3)))
    check f.sent.len == 3 and q.held()
    waitFor q.stop()

  test "a reply that does not say what was sent holds the payer":
    let f = fake()
    f.answers[commitment(1)] =
      SendOutcome(answer: Answer.err(refusal(fkTooLarge)), sent: snUnknown)
    let q = f.queue(Roomy)
    discard waitFor q.register(call(commitment(1)))
    check q.held()
    waitFor q.stop()

  test "3: a caller cancelled after the dispatch is cancelled; the reply still holds the payer":
    let f = fake(300.milliseconds)
    let q = f.queue(Roomy)
    let a = q.register(call(commitment(1)))
    pause(50)
    check f.sent.len == 1
    waitFor a.cancelAndWait()
    check a.cancelled()
    pause(400) # the send has answered `pending`
    check q.held()
    let b = q.register(call(commitment(2)))
    pause(100)
    check not b.finished() and f.sent.len == 1
    f.onChain.add commitment(1)
    discard waitFor b
    check f.sent.len == 2
    waitFor q.stop()

  test "4: a cancelled waiter leaves the queue and never dispatches":
    let f = fake()
    let q = f.queue(Roomy)
    discard waitFor q.register(call(commitment(1)))
    let b = q.register(call(commitment(2)))
    pause(50)
    check q.waiting() == 1
    waitFor b.cancelAndWait()
    check b.cancelled() and q.waiting() == 0
    f.onChain.add commitment(1)
    pause(200)
    check f.sent.len == 1 and not q.held()
    waitFor q.stop()

  test "4: a waiter two callers share stays while one of them is left":
    let f = fake()
    let q = f.queue(Roomy)
    discard waitFor q.register(call(commitment(1)))
    let b1 = q.register(call(commitment(2)))
    let b2 = q.register(call("0x" & commitment(2).toUpperAscii))
    pause(50)
    check q.waiting() == 1
    waitFor b1.cancelAndWait()
    check q.waiting() == 1
    f.onChain.add commitment(1)
    let o = waitFor b2
    check o.answer == pendingOf(commitment(2)).answer and f.sent.len == 2
    waitFor q.stop()

  test "5: every payer the request names shares the one queue: the fee is the module's payer's":
    let f = fake()
    let q = f.queue(
      Timing(
        waitBound: 4.seconds,
        holdBound: 8.seconds,
        pollEvery: 50.milliseconds,
        maxWaiters: 4,
      )
    )
    discard waitFor q.register(call(commitment(1), payer = PayerHex))
    let b = q.register(call(commitment(2), payer = "0X" & PayerHex.toUpperAscii))
    let c = q.register(call(commitment(3), payer = PayerB58))
    let d = q.register(call(commitment(4), payer = ""))
    let e = q.register(call(commitment(5), payer = OtherPayer))
    pause(100)
    check q.waiting() == 4 and f.sent.len == 1
    check not (b.finished() or c.finished() or d.finished() or e.finished())
    # In turn, each sent as given: the crate resolves the payer.
    f.onChain.add commitment(1)
    discard waitFor b
    check f.sent[^1].payer == "0X" & PayerHex.toUpperAscii
    f.onChain.add commitment(2)
    discard waitFor c
    f.onChain.add commitment(3)
    discard waitFor d
    check f.sent[^1].payer == ""
    f.onChain.add commitment(4)
    discard waitFor e
    check f.sent.len == 5 and f.sent[^1].payer == OtherPayer
    waitFor q.stop()

  test "one identity at once: one send, both callers its answer":
    let f = fake(100.milliseconds)
    let q = f.queue(Roomy)
    let a = q.register(call(commitment(1)))
    let b = q.register(call(commitment(1), config = "0x" & Config.toUpperAscii))
    let oa = waitFor a
    let ob = waitFor b
    check f.sent.len == 1 and oa.answer == ob.answer
    waitFor q.stop()

  test "the holder's identity again: sent at once, the crate's shared reply, the hold kept":
    let f = fake()
    let q = f.queue()
    let first = waitFor q.register(call(commitment(1)))
    pause(700)
    let again = waitFor q.register(call(commitment(1)))
    check again.answer == first.answer and f.sent.len == 2
    # The repeat sent nothing new: the hold still ends 1600 ms after the first send, not
    # 1600 ms after the repeat (about 2300 ms).
    pause(1250) # about 2000 ms
    check not q.held()
    waitFor q.stop()

  test "a send the wallet failed: failed, held to the hold's end; its repeat sends nothing":
    # G653, Fable's addendum §7: the error may have left, so the payer stays held under the
    # same bound; the caller is told `failed`; a repeat gets the crate's stored reply.
    let f = fake()
    f.answers[commitment(1)] = erroredOf()
    let q = f.queue()
    let a = waitFor q.register(call(commitment(1)))
    check a.answer.isErr and a.answer.error.kind == fkFailed
    check "wallet_ffi error 7" in a.answer.error.detail
    check a.sent == snSent and q.held() and f.submitted == @[commitment(1)]
    # Another identity waits behind it, and is answered failed at the bound, nothing sent.
    let b = waitFor q.register(call(commitment(2)))
    check b.answer.isErr and "not confirmed" in b.answer.error.detail
    check f.sent.len == 1 and q.held()
    pause(300) # about 700 ms after the send
    let again = waitFor q.register(call(commitment(1)))
    check again.answer == a.answer and f.sent.len == 2 and f.submitted.len == 1
    # The repeat left the hold as it was: it ends 1600 ms after the send, not 1600 ms after
    # the repeat (about 2300 ms).
    pause(1250) # about 2000 ms
    check not q.held()
    discard waitFor q.register(call(commitment(3)))
    check f.submitted == @[commitment(1), commitment(3)] and q.held()
    waitFor q.stop()

  test "6: a full queue answers failed, nothing sent; a waiting identity still joins":
    let f = fake()
    let q = f.queue(Roomy)
    discard waitFor q.register(call(commitment(1)))
    let b = q.register(call(commitment(2)))
    let c = q.register(call(commitment(3)))
    pause(50)
    check q.waiting() == 2
    let d = waitFor q.register(call(commitment(4)))
    check d.answer.isErr and d.answer.error.kind == fkFailed and d.sent == snNothing
    check "2 registrations already wait; nothing was sent" == d.answer.error.detail
    let e = q.register(call(commitment(3)))
    pause(50)
    check not e.finished() and q.waiting() == 2 and f.sent.len == 1
    # The holder's own identity is never refused: it shares the crate's reply.
    let h = waitFor q.register(call(commitment(1)))
    check h.answer.isOk and f.sent.len == 2
    f.onChain.add commitment(1)
    discard waitFor b
    f.onChain.add commitment(2)
    let oc = waitFor c
    let oe = waitFor e
    check oc.answer == oe.answer and f.sent.len == 4
    waitFor q.stop()

  test "stop: the send's task cancelled and awaited, every waiter answered stopping":
    let f = fake(5.seconds)
    let q = f.queue(Roomy)
    let a = q.register(call(commitment(1)))
    let b = q.register(call(commitment(2)))
    pause(50)
    check f.sent.len == 1 and q.waiting() == 1
    let began = Moment.now()
    waitFor q.stop()
    check Moment.now() - began < 1.seconds
    # `stop` has answered both; each caller's own continuation runs on a later turn of the
    # loop.
    pause(20)
    check q.tasksLeft() == 0
    check a.completed() and a.outcome.cancelled
    check b.completed() and b.outcome.answer.isErr
    check b.outcome.answer.error.kind == fkStopping
    let late = waitFor q.register(call(commitment(3)))
    check late.answer.isErr and late.answer.error.kind == fkStopping
    check f.sent.len == 1

  test "stop while a payer is held and polled":
    let f = fake()
    let q = f.queue(Roomy)
    discard waitFor q.register(call(commitment(1)))
    pause(120)
    check q.held() and f.polls > 0
    waitFor q.stop()
    check q.tasksLeft() == 0
    let polls = f.polls
    pause(150)
    check f.polls == polls
