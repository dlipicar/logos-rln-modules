## rln_module's method calls: `call`, which every method handler uses, and `respond`, which
## turns the crate's answer, or the invocation's own failure, into the contract's response
## (plan §3.4, DECISIONS I191) [IMPL].
##
## `call` dispatches its method once. It binds the invocation's result before `respond` reads
## it, and `respond` is a proc, so its argument is evaluated once whatever a caller passes.
## Before I191 `call` passed `await m.invoke(...)` straight to a `respond` template, which
## substituted the expression at each of its uses. That dispatched every method twice: a
## proof reserved two message ids, and a proof's check answered the second dispatch's
## `duplicate`.

{.push raises: [], gcsafe.}

import std/json
import pkg/chronos
import pkg/results
import logos_sdk_common/iface/outcome

import ../../generated/rln_module_types
import ./[census, replies]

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

proc respond*[T](
    R: typedesc[T], a: Result[Answer, InvocationFailure]
): Result[T, InvocationFailure] =
  ## The contract's response for `a`: `{ value }`, `{ failure }`, or the invocation's own
  ## failure (a cancelled call).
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
          typeof(default(T).arm_Map_failure)(failure: rlnFailure(answer.error)),
      )
    )

template call*(m: typed, R: typedesc, meth: string, args: openArray[JsonNode]): untyped =
  ## `meth(args)` on `m`'s lane, answered as `R`, in an `async` handler: one dispatch, through
  ## `m.invoke(meth, argsText)` at the call's site. Each parameter is used once. The call is
  ## counted as `arrived` (the census, G656) before it is invoked.
  mixin invoke
  let name = meth
  tally("arrived", name)
  let reply = await m.invoke(name, argsJson(args))
  respond(R, reply)
