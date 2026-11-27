## lez_rln_module's registrations, one in flight at a time (planning's ruling (a) with
## Fable's changes, 2026-11-27; DECISIONS G652-G655) [IMPL].
##
## The crate reads a transaction's nonce from confirmed state, and its send lock covers the
## submission only (wallet.rs:335-347 at d9f8b3d5). Two registrations inside one settlement
## window carry one nonce, both answer `pending`, and the sequencer drops one with nothing said
## (upstream draft 242; 7a.4 saw "Nonce mismatch" in the fee step). Every registration's fee is
## paid by the module's own payer, whatever payer the request names (`fee_payer_hex`,
## lib.rs:426-432; `LEZ_RLN_PAYER` is refused at the start, L11), so they all share that
## payer's nonce. So the module has one registration in flight [G654]:
##
## - **The wait holds no thread.** A call waits for its turn as an await on the module thread,
##   before any lane is entered, so every other method is served meanwhile.
## - **The queue's task owns the send** (`run`): the dispatch, its reply, and the hold the
##   reply decides. A caller cancelled after the dispatch is told CANCELLED; the task still
##   reads the reply. The payer is held from before the dispatch.
## - **The hold** lasts until the registration is on the chain (`get_membership`, every
##   `pollEvery`), a reply shows nothing was sent, or `holdBound` (300 s, the crate's
##   in-flight figure, lib.rs:84) has passed since the last send.
## - **The bound answers the waiter, never frees the payer.** A call still waiting for its turn
##   after `waitBound` (150 s, inside rln's 190 s, provider.rs:46) is answered `failed`, with
##   nothing sent.
## - **One identity shares a turn.** A call for the identity whose send is out shares that
##   send's answer; one for the identity that holds the payer is sent at once (the crate
##   shares its own in-flight reply, lib.rs:983-1010, or answers `already_registered`); one for
##   an identity already waiting joins that waiter. The shared reply is known by its text, and
##   leaves the hold as it was.
## - **A send the wallet failed** is answered `failed` (`answerOf`), and still holds the payer
##   under the same 300 s: it may have left [G653, Fable's addendum §7]. Its repeat gets the
##   crate's stored reply, answered the same way, and sends nothing.
## - **A bounded queue.** At most `maxWaiters` registrations wait; the next call is answered
##   `failed`.
## - **A caller that has gone never sends.** A waiter with no caller left is dropped, and the
##   check is made again just before the dispatch.
##
## An identity is its registry's account, as the crate resolves it (lib.rs:151-199,
## wallet.rs:1208: 64 hex characters with or without `0x`, or base58), and its commitment.
##
## All of it runs on the module thread. `stop` cancels and awaits the queue's task (destroy).
##
## The census (G656) counts each call's take (`queue`: `new`, `joined_sending`,
## `joined_waiting`, `full`, `stopping`), each caller's end (`caller`: `answered`, `bounded`,
## `cancelled_waiting`, `cancelled_sending`) and each waiter's end (`waiter`: `send`, `gone`,
## `stopped`). A waiter is shared by the calls that join it, so its ends are counted apart
## from its callers'.

{.push raises: [], gcsafe.}

import std/strutils
import pkg/[chronos, results]
import ./[census, replies]

export replies.Sent

type
  RegisterCall* = object
    ## `register_member`'s arguments, as the request gives them; sent to the crate unchanged.
    config*: string
    payer*: string
    commitment*: string
    rateLimit*: int64

  SendOutcome* = object
    answer*: Answer ## what the caller is told
    sent*: Sent ## what the reply says was done, for the hold
    reply*: string
      ## the crate's reply text, as the dispatch answered it; "" when none. A call for the
      ## holder's identity whose reply is the holder's last one is the crate's shared
      ## in-flight reply, and sent nothing [G653]
    cancelled*: bool ## the send's invocation was cancelled (destroy): nothing more is known

  SendProc* = proc(call: RegisterCall): Future[SendOutcome] {.async: (raises: []), gcsafe.}
    ## The dispatch of `register_member` on its lane, and its reply.
  LandedProc* = proc(config, commitment: string): Future[bool] {.async: (raises: []), gcsafe.}
    ## Whether the membership is on the chain (`get_membership`'s `registered`).

  Timing* = object
    waitBound*: Duration ## how long a call waits for its turn
    holdBound*: Duration ## how long a send holds its payer at most
    pollEvery*: Duration ## how often a held payer's registration is read
    maxWaiters*: int ## how many registrations may wait

  Waiter = ref object
    identity: string
    call: RegisterCall
    callers: int ## the calls awaiting this one; 0: nobody is left
    dispatched: bool
    started: Future[void].Raising([CancelledError]) ## the dispatch began (or the queue stopped)
    done: Future[void].Raising([CancelledError]) ## `outcome` is set
    outcome: SendOutcome

  Payer = ref object
    ## The fee payer's turn: the module's own payer, whose nonce every registration uses.
    holder: string ## the identity whose send holds the payer; "" when free
    holdCall: RegisterCall ## its arguments, for the poll
    lastSent: string ## the crate's reply text to the holder's last send, as it shares it
    heldUntil: Moment
    nextPoll: Moment
    sending: Waiter ## the waiter whose dispatch is out; nil when none
    waiters: seq[Waiter] ## in arrival order
    wake: AsyncEvent
    runner: Future[void].Raising([CancelledError])

  Registrations* = ref object
    send: SendProc
    landed: LandedProc
    timing: Timing
    payer: Payer
    stopping: bool

const
  DefaultTiming* = Timing(
    waitBound: 150.seconds,
    holdBound: 300.seconds,
    pollEvery: 2.seconds,
    maxWaiters: 4,
  ) ## [IMPL; G652]

# Keys ----------------------------------------------------------------------------------

const Base58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"

func base58Account*(text: string): string =
  ## The crate's `base58::decode32` (base58.rs at d9f8b3d5) as 64 lowercase hex; "" when it
  ## refuses the text.
  var bytes = @[0'u8]
  for c in text:
    let value = Base58.find(c)
    if value < 0:
      return ""
    var carry = uint32(value)
    for b in bytes.mitems:
      carry += uint32(b) * 58
      b = uint8(carry and 0xff)
      carry = carry shr 8
    while carry > 0:
      bytes.add uint8(carry and 0xff)
      carry = carry shr 8
  for c in text:
    if c != '1':
      break
    bytes.add 0'u8
  while bytes.len > 1 and bytes[^1] == 0 and bytes.len > 32:
    bytes.setLen(bytes.len - 1)
  if bytes.len > 32:
    return ""
  var full = newSeq[uint8](32 - bytes.len)
  for i in countdown(bytes.high, 0):
    full.add bytes[i]
  for b in full:
    result.add toHex(b, 2).toLowerAscii

func stripHex(text: string): string =
  let t = text.strip
  if t.startsWith("0x") or t.startsWith("0X"): t[2 .. ^1] else: t

func accountKey*(text: string): string =
  ## An account as the crate resolves it (`resolve_account_id`, lib.rs:193-199):
  ## 64 characters after `0x` pass as hex, anything else is base58 of the trimmed text. In
  ## lowercase hex; "" when the crate would resolve nothing.
  let h = stripHex(text)
  if h.len == 64:
    return h.toLowerAscii
  base58Account(text.strip)

func commitmentKey*(text: string): string =
  ## A commitment as the crate reads it (`hex_to_bytes32`): hex, `0x` or not, any case.
  stripHex(text).toLowerAscii

# The queue -----------------------------------------------------------------------------

proc new*(
    T: type Registrations, send: SendProc, landed: LandedProc, timing = DefaultTiming
): Registrations =
  Registrations(
    send: send, landed: landed, timing: timing, payer: Payer(wake: newAsyncEvent())
  )

func stoppingOutcome(): SendOutcome =
  SendOutcome(answer: Answer.err(refusal(fkStopping)), sent: snNothing)

proc release(p: Payer) =
  p.holder = ""
  p.holdCall = RegisterCall()
  p.lastSent = ""

proc finish(w: Waiter, o: SendOutcome) =
  if w.done.finished():
    return # answered already: its callers may not have read it yet
  w.outcome = o
  if not w.started.finished():
    w.started.complete()
  if not w.done.finished():
    w.done.complete()

proc nextWaiter(p: Payer): int =
  ## The waiter to dispatch now: the first with a caller left, when the payer is free; when
  ## it is held and no send is out, the first for the holder's own identity. -1: none.
  if p.sending != nil:
    return -1
  for i, w in p.waiters:
    if w.callers > 0 and (p.holder.len == 0 or w.identity == p.holder):
      return i
  -1

proc dropGone(p: Payer) =
  var kept: seq[Waiter]
  for w in p.waiters:
    if w.callers > 0:
      kept.add w
    else:
      tally("waiter", "gone")
  p.waiters = kept

proc run(q: Registrations, p: Payer) {.async: (raises: [CancelledError]).} =
  ## The queue's task: dispatches in turn, holds, polls, and ends once the payer is free with
  ## nobody waiting.
  while not q.stopping:
    p.dropGone()
    if p.holder.len > 0 and p.sending == nil:
      let now = Moment.now()
      if now >= p.heldUntil:
        p.release()
      elif now >= p.nextPoll:
        let call = p.holdCall
        let landed = await q.landed(call.config, call.commitment)
        if q.stopping:
          break
        p.nextPoll = Moment.now() + q.timing.pollEvery
        if landed:
          p.release()
        continue
    let i = p.nextWaiter()
    if i >= 0:
      # Nothing is awaited between this choice and the dispatch: a caller that has gone was
      # dropped above, and none can leave in between.
      let w = p.waiters[i]
      p.waiters.delete(i)
      let shared = p.holder.len > 0
      if not shared:
        p.holder = w.identity
        p.holdCall = w.call
        p.heldUntil = Moment.now() + q.timing.holdBound
      p.sending = w
      w.dispatched = true
      tally("waiter", "send")
      w.started.complete()
      let o = await q.send(w.call)
      p.sending = nil
      if q.stopping or o.cancelled:
        w.finish(if o.cancelled: o else: stoppingOutcome())
        break
      # A shared call the crate answered with the holder's own `pending` reply sent nothing.
      # Its text is compared, not the answer: a send the wallet failed is answered `failed`,
      # and its repeat is the same stored reply [G653].
      let again = shared and o.reply.len > 0 and o.reply == p.lastSent
      if o.sent == snNothing or again:
        if not shared:
          p.release()
      else:
        p.heldUntil = Moment.now() + q.timing.holdBound
        p.nextPoll = Moment.now() + q.timing.pollEvery
        p.lastSent = o.reply
      w.finish(o)
      continue
    if p.holder.len == 0 and p.waiters.len == 0:
      break
    p.wake.clear()
    let until =
      if p.holder.len > 0:
        min(p.heldUntil, p.nextPoll)
      else:
        Moment.now() + q.timing.pollEvery
    discard await withTimeout(p.wake.wait(), max(until - Moment.now(), 1.milliseconds))

proc ensureRunner(q: Registrations, p: Payer) =
  if p.runner.isNil or p.runner.finished():
    p.runner = q.run(p)
  else:
    p.wake.fire()

proc leave(p: Payer, w: Waiter) =
  ## One caller of `w` has gone; with none left, an undispatched `w` leaves the queue.
  dec w.callers
  if w.callers <= 0 and not w.dispatched:
    let i = p.waiters.find(w)
    if i >= 0:
      p.waiters.delete(i)
      tally("waiter", "gone")
    p.wake.fire()

proc awaitTurn(
    q: Registrations, p: Payer, w: Waiter, arrived: Moment
): Future[SendOutcome] {.async: (raises: [CancelledError]).} =
  ## One caller's wait on `w`, already counted in `w.callers`: for its turn, bounded by
  ## `waitBound` from `arrived`, then for its send's answer, which is not bounded here.
  try:
    if not w.started.finished():
      let left = arrived + q.timing.waitBound - Moment.now()
      var turn = false
      if left > ZeroDuration:
        turn = await withTimeout(join(w.started), left)
      if not turn and not w.dispatched and not w.done.finished():
        p.leave(w)
        tally("caller", "bounded")
        return SendOutcome(
          answer: Answer.err(
            refusal(
              fkFailed,
              "an earlier registration from this payer is not confirmed after " &
                $q.timing.waitBound.seconds & " s; this one waited and nothing was sent",
            )
          ),
          sent: snNothing,
        )
    await join(w.done)
  except CancelledError as e:
    tally("caller", if w.dispatched: "cancelled_sending" else: "cancelled_waiting")
    p.leave(w)
    raise e
  dec w.callers
  tally("caller", "answered")
  w.outcome

proc register*(
    q: Registrations, call: RegisterCall
): Future[SendOutcome] {.async: (raises: [CancelledError]).} =
  ## `register_member` through the queue. Nothing is awaited before the call is counted, so
  ## a caller cancelled at any await is a caller that has gone (G652).
  if q.stopping:
    tally("queue", "stopping")
    return stoppingOutcome()
  let arrived = Moment.now()
  let config = accountKey(call.config)
  let identity =
    (if config.len > 0: config else: "text:" & call.config) & "/" &
    commitmentKey(call.commitment)
  let p = q.payer
  # The identity whose send is out: its answer is this call's too.
  if p.sending != nil and p.sending.identity == identity:
    let w = p.sending
    inc w.callers
    tally("queue", "joined_sending")
    return await q.awaitTurn(p, w, arrived)
  # An identity already waiting: join it.
  for w in p.waiters:
    if w.identity == identity and w.callers > 0:
      inc w.callers
      tally("queue", "joined_waiting")
      return await q.awaitTurn(p, w, arrived)
  if identity != p.holder and p.waiters.len >= q.timing.maxWaiters:
    tally("queue", "full")
    return SendOutcome(
      answer: Answer.err(
        refusal(
          fkFailed, $p.waiters.len & " registrations already wait; nothing was sent"
        )
      ),
      sent: snNothing,
    )
  let w = Waiter(
    identity: identity,
    call: call,
    callers: 1,
    started: Future[void].Raising([CancelledError]).init("lez_rln_module.payers.started"),
    done: Future[void].Raising([CancelledError]).init("lez_rln_module.payers.done"),
  )
  p.waiters.add w
  tally("queue", "new")
  q.ensureRunner(p)
  await q.awaitTurn(p, w, arrived)

proc stop*(q: Registrations): Future[void] {.async: (raises: []).} =
  ## Destroy: no new turn, the queue's task cancelled and awaited (its send's wait, its poll
  ## and their timers), and every call still waiting answered `stopping`.
  q.stopping = true
  let p = q.payer
  if not p.runner.isNil and not p.runner.finished():
    await cancelAndWait(p.runner)
  if p.sending != nil:
    p.sending.finish(stoppingOutcome())
  for w in p.waiters:
    if not w.done.finished():
      tally("waiter", "stopped")
    w.finish(stoppingOutcome())

func waiting*(q: Registrations): int =
  ## How many registrations wait for their turn (for the suites).
  q.payer.waiters.len

func held*(q: Registrations): bool =
  ## Whether the payer is held (for the suites).
  q.payer.holder.len > 0

func tasksLeft*(q: Registrations): int =
  ## What of the queue is still unfinished: its task, and the answers its callers await (for
  ## the suites: 0 after `stop`).
  let p = q.payer
  if not p.runner.isNil and not p.runner.finished():
    inc result
  if p.sending != nil and not p.sending.done.finished():
    inc result
  for w in p.waiters:
    if not w.done.finished():
      inc result
