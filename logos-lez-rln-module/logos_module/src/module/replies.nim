## The crate's replies, read as the contract's typed results (plan §3.4; DECISIONS G540,
## G541; the owner's Q3 (a)). A reply is what the scaffold's dispatch answers, byte for byte
## the generator's: for a `tstr` method one JSON string literal holding the crate's text, or
## the SDK's rejection object (`{"code":…,"message":…,"origin":…}`) for a call the
## dispatch refused. Fable's four conditions are applied here:
## 1. a text beyond its method's bound is `too-large`;
## 2. failures are typed;
## 3. the crate's empty text is `failed`, and `register_member`'s refusal object
##    `{"error":"<kind>: <reason>"}` is the failure code of its kind;
## 4. a value is one JSON document (RFC 8259, checked strictly), else `failed`.
## And one of the queue's (G653, Fable's addendum §7): a registration whose wallet send failed,
## which the crate answers `pending` around a result of `"success":false`, is `failed`, with
## the wallet's error in the detail. `sentOf` still reads it as sent, so the payer stays held.
## Pure procedures, so the implementation suite tests them alone.

{.push raises: [], gcsafe.}

import std/[json, strutils]
import pkg/results

type
  ReplyStatus* = enum
    rsReply ## the dispatch answered `text`
    rsUnknownMethod ## the dispatch has no such method
    rsTooLong ## the scaffold could not carry the reply

  Reply* = object
    status*: ReplyStatus
    text*: string

  FailureKind* = enum
    fkFailed = "failed"
    fkTooLarge = "too-large"
    fkStopping = "stopping"
    fkInvalidCommitment = "invalid-commitment"
    fkInvalidRateLimit = "invalid-rate-limit"
    fkRegistryFull = "registry-full"
    fkTreeFull = "tree-full"
    fkInsufficientBalance = "insufficient-balance"

  Refusal* = object
    kind*: FailureKind
    detail*: string ## empty: none

  Answer* = Result[string, Refusal]
    ## the crate's JSON text (a `value`), or a typed failure

const
  MaxDetail* = 256 ## `lez_rln.failure`'s `detail` bound, in bytes
  ## Each method's `value` bound, in bytes (lez_rln_module.cddl).
  Bounds* = [
    ("get_valid_roots", 65536),
    ("get_merkle_proofs", 4194304),
    ("register_member", 16384),
    ("get_native_balance", 4096),
    ("get_membership", 4096),
    ("get_registry_bounds", 4096),
    ("wallet_status", 8192),
    ("use_network", 8192),
    ("get_fee_state", 16384),
    ("check_registry", 8192),
  ]
  ## `register_member`'s refusal kinds (the crate's, since 5.1.0; lib.rs at d9f8b3d5).
  RefusalKinds = [
    ("invalid_commitment", fkInvalidCommitment),
    ("invalid_rate_limit", fkInvalidRateLimit),
    ("registry_full", fkRegistryFull),
    ("tree_full", fkTreeFull),
    ("insufficient_balance", fkInsufficientBalance),
  ]

func boundOf*(meth: string): int =
  for (name, bound) in Bounds:
    if name == meth:
      return bound
  0

func clip*(detail: string, limit = MaxDetail): string =
  ## `detail` cut to `limit` bytes at a UTF-8 boundary, with "..." when cut.
  if detail.len <= limit:
    return detail
  var n = limit - 3
  while n > 0 and (uint8(detail[n]) and 0xC0'u8) == 0x80'u8:
    dec n
  detail[0 ..< n] & "..."

func refusal*(kind: FailureKind, detail = ""): Refusal =
  Refusal(kind: kind, detail: clip(detail))

const MaxDepth = 512 ## [IMPL] the nesting the strict check reads; deeper is not a value

func skipWs(t: string, i: var int) =
  while i < t.len and t[i] in {' ', '\t', '\n', '\r'}:
    inc i

func word(t: string, i: var int, w: string): bool =
  if i + w.len <= t.len and t[i ..< i + w.len] == w:
    i += w.len
    return true
  false

func digits(t: string, i: var int): bool =
  let start = i
  while i < t.len and t[i] in {'0' .. '9'}:
    inc i
  i > start

func jsonString(t: string, i: var int): bool =
  inc i # the opening quote
  while i < t.len:
    let c = t[i]
    if c == '"':
      inc i
      return true
    if uint8(c) < 0x20:
      return false
    inc i
    if c == '\\':
      if i >= t.len:
        return false
      case t[i]
      of '"', '\\', '/', 'b', 'f', 'n', 'r', 't':
        inc i
      of 'u':
        if i + 4 >= t.len:
          return false
        for k in 1 .. 4:
          if t[i + k] notin {'0' .. '9', 'a' .. 'f', 'A' .. 'F'}:
            return false
        i += 5
      else:
        return false
  false

func jsonNumber(t: string, i: var int): bool =
  if i < t.len and t[i] == '-':
    inc i
  if i < t.len and t[i] == '0':
    inc i
  elif not digits(t, i):
    return false
  if i < t.len and t[i] == '.':
    inc i
    if not digits(t, i):
      return false
  if i < t.len and t[i] in {'e', 'E'}:
    inc i
    if i < t.len and t[i] in {'+', '-'}:
      inc i
    if not digits(t, i):
      return false
  true

func jsonValue(t: string, i: var int, depth: int): bool =
  if depth > MaxDepth or i >= t.len:
    return false
  case t[i]
  of '{', '[':
    let isObject = t[i] == '{'
    let close = if isObject: '}' else: ']'
    inc i
    skipWs(t, i)
    if i < t.len and t[i] == close:
      inc i
      return true
    while true:
      if isObject:
        if i >= t.len or t[i] != '"' or not jsonString(t, i):
          return false
        skipWs(t, i)
        if i >= t.len or t[i] != ':':
          return false
        inc i
        skipWs(t, i)
      if not jsonValue(t, i, depth + 1):
        return false
      skipWs(t, i)
      if i >= t.len:
        return false
      if t[i] == close:
        inc i
        return true
      if t[i] != ',':
        return false
      inc i
      skipWs(t, i)
  of '"':
    return jsonString(t, i)
  of 't':
    return word(t, i, "true")
  of 'f':
    return word(t, i, "false")
  of 'n':
    return word(t, i, "null")
  else:
    return jsonNumber(t, i)

func strictDocument*(text: string): bool =
  ## Whether `text` is exactly one JSON text under RFC 8259, whitespace around it allowed.
  ## Stricter than std/json, which takes a trailing comma and comments.
  var i = 0
  skipWs(text, i)
  if not jsonValue(text, i, 0):
    return false
  skipWs(text, i)
  i == text.len

proc parsed(text: string): Opt[JsonNode] =
  try:
    Opt.some(parseJson(text))
  except CatchableError:
    Opt.none(JsonNode)

proc refusalOf(doc: JsonNode): Opt[Refusal] =
  ## `{"error":"<kind>: <reason>"}`, the object's only key.
  if doc.kind != JObject or doc.len != 1 or not doc.hasKey("error"):
    return Opt.none(Refusal)
  let e = doc{"error"}
  if e.isNil or e.kind != JString:
    return Opt.none(Refusal)
  let text = e.getStr
  let at = text.find(':')
  let kind = (if at < 0: text else: text[0 ..< at]).strip
  let reason = (if at < 0: "" else: text[at + 1 .. ^1]).strip
  for (name, fk) in RefusalKinds:
    if name == kind:
      return Opt.some(refusal(fk, reason))
  Opt.some(refusal(fkFailed, text))

proc sendFailureOf(doc: JsonNode): Opt[Refusal] =
  ## [G653] `register_member`'s reply to a send the wallet failed: `pending` true around a
  ## `tx_result` that says `"success":false` (lib.rs:1005-1021 at d9f8b3d5, and the watcher's
  ## re-send at lib.rs:763-768; wallet.rs:1355-1365). The crate carries `tx_result` as a
  ## string holding the wallet's JSON text. Whether the transaction left is not known, so the
  ## detail says it may still land.
  let p = doc{"pending"}
  if p.isNil or p.kind != JBool or not p.getBool:
    return Opt.none(Refusal)
  let carried = doc{"tx_result"}
  if carried.isNil:
    return Opt.none(Refusal)
  let r =
    case carried.kind
    of JString:
      parsed(carried.getStr).valueOr:
        return Opt.none(Refusal)
    of JObject:
      carried
    else:
      return Opt.none(Refusal)
  if r.kind != JObject:
    return Opt.none(Refusal)
  let ok = r{"success"}
  if ok.isNil or ok.kind != JBool or ok.getBool:
    return Opt.none(Refusal)
  let e = r{"error"}
  let why = (if not e.isNil and e.kind == JString: e.getStr.strip else: "")
  let h = r{"tx_hash"}
  let hash = (if not h.isNil and h.kind == JString: h.getStr.strip else: "")
  var detail = "the wallet's send failed (" & (if why.len > 0: why else: "no error given")
  if hash.len > 0:
    detail.add ", tx " & hash
  detail.add "); it may still land, so confirm with get_membership"
  Opt.some(refusal(fkFailed, detail))

proc answerOf*(meth: string, reply: Reply): Answer =
  ## The typed result of `meth`'s reply.
  case reply.status
  of rsUnknownMethod:
    return Answer.err(refusal(fkFailed, "the crate has no method " & meth))
  of rsTooLong:
    return Answer.err(refusal(fkTooLarge))
  of rsReply:
    discard
  let outer = parsed(reply.text).valueOr:
    return Answer.err(refusal(fkFailed, "an unreadable reply"))
  case outer.kind
  of JString:
    discard
  of JObject:
    # The SDK's rejection: the dispatch refused the call's arguments.
    let m = outer{"message"}
    let msg =
      if not m.isNil and m.kind == JString: m.getStr else: "the call was refused"
    return Answer.err(refusal(fkFailed, msg))
  else:
    return Answer.err(refusal(fkFailed, "an unreadable reply"))
  let text = outer.getStr
  if text.len == 0:
    # The crate's error answer; its log says why.
    return Answer.err(refusal(fkFailed))
  let bound = boundOf(meth)
  if bound == 0 or text.len > bound:
    return Answer.err(refusal(fkTooLarge, $text.len & " bytes"))
  if not strictDocument(text):
    return Answer.err(refusal(fkFailed, "the crate's reply is not one JSON document"))
  let first = text.strip(trailing = false)[0]
  if first notin {'{', '['}:
    return
      Answer.err(refusal(fkFailed, "the crate's reply is not a JSON object or array"))
  if meth == "register_member" and first == '{':
    let doc = parsed(text).valueOr:
      return Answer.err(refusal(fkFailed, "the crate's reply is not JSON"))
    let r = refusalOf(doc)
    if r.isSome:
      return Answer.err(r.get)
    let f = sendFailureOf(doc)
    if f.isSome:
      return Answer.err(f.get)
  Answer.ok(text)

type Sent* = enum
  ## What a `register_member` reply says the crate did (src/module/payers.nim).
  snNothing ## nothing was sent: a refusal, `already_registered`, the crate's error answer
  snSent ## a transaction was submitted: `{"pending":true,…}`
  snUnknown ## the reply does not say; read as sent

proc sentOf*(reply: Reply): Sent =
  ## [IMPL; G653] Whether `register_member`'s reply shows a transaction may have gone out
  ## (lib.rs:940-1031 at d9f8b3d5). The crate's empty answer is nothing sent: every path to
  ## it returns before the submission, or after one `send_generic_tx` reported empty, whose
  ## in-flight entry the crate removes. A `wallet_ffi` error is not that path: the wallet
  ## answers `{"success":false,…}` (wallet.rs:1355-1365), and the crate answers it
  ## `pending:true` and keeps its in-flight entry. Whether the error came before or after the
  ## sequencer saw the transaction is not known, so it is read as sent, like any reply this
  ## cannot read: the payer is held, the safe side. `answerOf` answers that reply `failed`
  ## (Fable's addendum §7); the hold is the same. The wallet's error numbers are not sorted
  ## into sent and not sent: they are the pinned LEZ version's, and a wrong entry would free
  ## the payer into the race.
  case reply.status
  of rsUnknownMethod:
    return snNothing
  of rsTooLong:
    return snUnknown
  of rsReply:
    discard
  let outer = parsed(reply.text).valueOr:
    return snUnknown
  case outer.kind
  of JObject:
    return snNothing # the SDK's rejection: the dispatch refused the arguments
  of JString:
    discard
  else:
    return snUnknown
  let text = outer.getStr
  if text.len == 0:
    return snNothing
  let doc = parsed(text).valueOr:
    return snUnknown
  if doc.kind != JObject:
    return snUnknown
  if refusalOf(doc).isSome or doc.hasKey("already_registered"):
    return snNothing
  let p = doc{"pending"}
  if not p.isNil and p.kind == JBool and p.getBool:
    return snSent
  snUnknown

proc argsJson*(args: openArray[JsonNode]): string =
  ## The dispatch's argument array.
  var a = newJArray()
  for x in args:
    a.add x
  $a
