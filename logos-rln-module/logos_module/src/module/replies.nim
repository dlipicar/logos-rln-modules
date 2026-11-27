## The crate's replies, read as the contract's typed results (plan §3.4; DECISIONS G540,
## G541; the owner's Q3 (a)). A reply is what the scaffold's dispatch answers, byte for byte
## the generator's, in one of the crate's two dialects (docs/wire-binding.md at d9f8b3d5):
## - a `tstr` method: one JSON string literal holding the crate's compact JSON object, with a
##   failure as the in-band `{"error":{"class":…,"kind":…,"message":…}}`;
## - a `result` method: the envelope `{"error":null,"success":true,"value":…}`, or
##   `{"error":"<the typed object as JSON text>","success":false,"value":null}`.
## The SDK's rejection object (`{"code":…,"message":…,"origin":…}`) answers a call the dispatch
## refused. Fable's four conditions are applied here:
## 1. a text beyond its method's bound is `too_large`;
## 2. failures are typed: the in-band error and `success:false` are failures, never values;
## 3. a failure keeps the crate's `class`, `kind` and `message`;
## 4. a value is one JSON object (RFC 8259, checked strictly) of the method's dialect, else
##    `malformed_reply`.
## A `tstr` method's value is the crate's text; a `result` method's is the whole success
## envelope, as the generator wrote it. Pure procedures, so the implementation suite tests them
## alone.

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

  FailureClass* = enum
    fcNotReady = "not_ready"
    fcTransient = "transient"
    fcBudgetExhausted = "budget_exhausted"
    fcPermanent = "permanent"

  FailureKind* = enum
    ## The crate's kinds at d9f8b3d5 (lib.rs:111-151), then the module's own.
    fkUnknownRegistry = "unknown_registry"
    fkUnknownMembership = "unknown_membership"
    fkProviderFailure = "provider_failure"
    fkLocked = "locked"
    fkBadPassword = "bad_password"
    fkNoUsableMembership = "no_usable_membership"
    fkAmbiguousSelection = "ambiguous_selection"
    fkInvalidArgument = "invalid_argument"
    fkKeychainUnavailable = "keychain_unavailable"
    fkInternal = "internal"
    fkNotReady = "not_ready"
    fkTransient = "transient"
    fkBudgetExhausted = "budget_exhausted"
    fkPermanent = "permanent"
    fkStopping = "stopping"
    fkTooLarge = "too_large"
    fkMalformedReply = "malformed_reply"

  Refusal* = object
    class*: FailureClass
    kind*: FailureKind
    message*: string ## empty: none

  Answer* = Result[string, Refusal]
    ## the method's `value` text, or a typed failure

  Dialect* = enum
    dTstr ## a membership-management method
    dResult ## a rate-limiting method

const
  MaxMessage* = 1024 ## `rln.failure`'s `message` bound, in bytes
  ## Each method's dialect and `value` bound, in bytes (rln_module.cddl).
  Methods* = [
    ("unlock_keystore", dTstr, 4096),
    ("lock_keystore", dTstr, 4096),
    ("unlock_keystore_auto", dTstr, 4096),
    ("remember_keystore_password", dTstr, 4096),
    ("register_membership", dTstr, 16384),
    ("get_membership_state", dTstr, 4096),
    ("get_memberships", dTstr, 1048576),
    ("select_membership", dTstr, 16384),
    ("get_merkle_proof", dTstr, 262144),
    ("get_valid_roots", dTstr, 65536),
    ("generate_proof", dResult, 16384),
    ("validate_proof", dResult, 16384),
    ("get_epoch_quota", dResult, 4096),
    ("get_registry_parameters", dResult, 4096),
  ]

func methodOf*(meth: string): Opt[(Dialect, int)] =
  for (name, dialect, bound) in Methods:
    if name == meth:
      return Opt.some((dialect, bound))
  Opt.none((Dialect, int))

func clip*(text: string, limit = MaxMessage): string =
  ## `text` cut to `limit` bytes at a UTF-8 boundary, with "..." when cut.
  if text.len <= limit:
    return text
  var n = limit - 3
  while n > 0 and (uint8(text[n]) and 0xC0'u8) == 0x80'u8:
    dec n
  text[0 ..< n] & "..."

func refusal*(class: FailureClass, kind: FailureKind, message = ""): Refusal =
  Refusal(class: class, kind: kind, message: clip(message))

func malformed*(message: string): Refusal =
  refusal(fcPermanent, fkMalformedReply, message)

# The strict check (RFC 8259) --------------------------------------------------------------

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

func strictObject(text: string): bool =
  strictDocument(text) and text.strip(trailing = false).startsWith("{")

# The crate's typed error ------------------------------------------------------------------

proc typedError*(e: JsonNode): Opt[Refusal] =
  ## The crate's `{"class":…,"kind":…,"message":…}`, with a class and kind of the contract.
  if e.isNil or e.kind != JObject:
    return Opt.none(Refusal)
  let c = e{"class"}
  let k = e{"kind"}
  if c.isNil or c.kind != JString or k.isNil or k.kind != JString:
    return Opt.none(Refusal)
  var class: FailureClass
  var found = false
  for x in FailureClass:
    if $x == c.getStr:
      class = x
      found = true
  if not found:
    return Opt.none(Refusal)
  found = false
  var kind: FailureKind
  for x in FailureKind:
    if $x == k.getStr and x notin {fkStopping, fkTooLarge, fkMalformedReply}:
      kind = x
      found = true
  if not found:
    return Opt.none(Refusal)
  let m = e{"message"}
  let message = if not m.isNil and m.kind == JString: m.getStr else: ""
  Opt.some(refusal(class, kind, message))

# Replies ----------------------------------------------------------------------------------

proc tstrAnswer(text: string, bound: int): Answer =
  if not strictObject(text):
    return Answer.err(malformed("the crate's reply is not one JSON object"))
  let doc = parsed(text).valueOr:
    return Answer.err(malformed("the crate's reply is not JSON"))
  let e = doc{"error"}
  if not e.isNil:
    # [SPEC wire-binding.md] The in-band failure, under the reserved top-level key.
    let r = typedError(e).valueOr:
      return Answer.err(malformed("the crate's in-band error is not its typed object"))
    return Answer.err(r)
  if text.len > bound:
    return Answer.err(refusal(fcPermanent, fkTooLarge, $text.len & " bytes"))
  Answer.ok(text)

proc resultAnswer(text: string, bound: int): Answer =
  if not strictObject(text):
    return Answer.err(malformed("the crate's envelope is not one JSON object"))
  let doc = parsed(text).valueOr:
    return Answer.err(malformed("the crate's envelope is not JSON"))
  if doc.len != 3 or not doc.hasKey("success") or not doc.hasKey("value") or
      not doc.hasKey("error"):
    return Answer.err(malformed("the crate's envelope does not have its three keys"))
  let success = doc{"success"}
  if success.kind != JBool:
    return Answer.err(malformed("the envelope's success is not a boolean"))
  if success.getBool:
    if doc{"error"}.kind != JNull:
      return Answer.err(malformed("a successful envelope carries an error"))
    if doc{"value"}.kind != JObject:
      return Answer.err(malformed("the envelope's value is not a JSON object"))
    if text.len > bound:
      return Answer.err(refusal(fcPermanent, fkTooLarge, $text.len & " bytes"))
    return Answer.ok(text)
  let e = doc{"error"}
  if e.kind != JString:
    return Answer.err(malformed("a failed envelope's error is not text"))
  let inner = parsed(e.getStr).valueOr:
    return Answer.err(malformed("a failed envelope's error is not JSON"))
  let r = typedError(inner).valueOr:
    return Answer.err(malformed("a failed envelope's error is not the crate's typed object"))
  Answer.err(r)

proc answerOf*(meth: string, reply: Reply): Answer =
  ## The typed result of `meth`'s reply.
  let (dialect, bound) = methodOf(meth).valueOr:
    return Answer.err(refusal(fcPermanent, fkInternal, "not a method of the contract: " & meth))
  case reply.status
  of rsUnknownMethod:
    return Answer.err(refusal(fcPermanent, fkInternal, "the crate has no method " & meth))
  of rsTooLong:
    return Answer.err(refusal(fcPermanent, fkTooLarge))
  of rsReply:
    discard
  case dialect
  of dTstr:
    let outer = parsed(reply.text).valueOr:
      return Answer.err(malformed("an unreadable reply"))
    case outer.kind
    of JString:
      tstrAnswer(outer.getStr, bound)
    of JObject:
      # The SDK's rejection: the dispatch refused the call's arguments.
      let m = outer{"message"}
      let msg = if not m.isNil and m.kind == JString: m.getStr else: "the call was refused"
      Answer.err(refusal(fcPermanent, fkInvalidArgument, msg))
    else:
      Answer.err(malformed("an unreadable reply"))
  of dResult:
    let outer = parsed(reply.text).valueOr:
      return Answer.err(malformed("an unreadable reply"))
    if outer.kind == JObject and outer.hasKey("code") and outer.hasKey("origin"):
      let m = outer{"message"}
      let msg = if not m.isNil and m.kind == JString: m.getStr else: "the call was refused"
      return Answer.err(refusal(fcPermanent, fkInvalidArgument, msg))
    resultAnswer(reply.text, bound)

proc argsJson*(args: openArray[JsonNode]): string =
  ## The dispatch's argument array.
  var a = newJArray()
  for x in args:
    a.add x
  $a
