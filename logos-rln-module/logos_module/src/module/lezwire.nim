## The rln → lez_rln_module bridge's two translations (plan §3.2; DECISIONS G539), pure so the
## implementation suite tests them alone:
## - the crate's outbound call, `method(args_json)` as its typed client sends it (positional
##   arguments, liblogos_lez_rln_module.lidl at d9f8b3d5), to the typed request of
##   lez_rln_module's contract;
## - lez_rln_module's typed response back to the text the crate's client expects, which is what
##   the crate saw under the SDK: the sibling's reply as one JSON string literal.
##   - A `value` is that text.
##   - `failed`, `too-large` and `stopping` are the sibling's "" (its error answer), which the
##     crate reads as `provider_failure` (provider.rs:114-121).
##   - `register_member`'s five refusals are the sibling's refusal object
##     `{"error":"<kind>: <reason>"}` again, which the crate reads as the registry's refusal
##     (lib.rs:499-508).
##   - An invocation's own failure (a timeout, a route that is not ready) is an error reply,
##     which the crate logs and reads as `provider_failure`.

{.push raises: [], gcsafe.}

import std/json
import pkg/results

import logos_sdk_common/iface/outcome
import ../../generated/lez_rln_module_types

const
  LezModuleName* = "liblogos_lez_rln_module" ## the plugin name the crate's client calls
  ReplyError* = 0'i32 ## `lcn_shim_reply`'s `ok`: an error text
  ReplyOk* = 1'i32 ## the result's JSON
  ReplyNoClient* = 2'i32 ## the SDK's no-client answer (F8.4)

type
  LezCallKind* = enum
    lcGetValidRoots = "get_valid_roots"
    lcGetMerkleProofs = "get_merkle_proofs"
    lcRegisterMember = "register_member"
    lcGetNativeBalance = "get_native_balance"
    lcGetMembership = "get_membership"
    lcGetRegistryBounds = "get_registry_bounds"
    lcWalletStatus = "wallet_status"
    lcUseNetwork = "use_network"
    lcGetFeeState = "get_fee_state"
    lcCheckRegistry = "check_registry"

  LezCall* = object
    case kind*: LezCallKind
    of lcGetValidRoots: getValidRoots*: LezRlnGetValidRootsRequest
    of lcGetMerkleProofs: getMerkleProofs*: LezRlnGetMerkleProofsRequest
    of lcRegisterMember: registerMember*: LezRlnRegisterMemberRequest
    of lcGetNativeBalance: getNativeBalance*: LezRlnGetNativeBalanceRequest
    of lcGetMembership: getMembership*: LezRlnGetMembershipRequest
    of lcGetRegistryBounds: getRegistryBounds*: LezRlnGetRegistryBoundsRequest
    of lcWalletStatus: walletStatus*: LezRlnWalletStatusRequest
    of lcUseNetwork: useNetwork*: LezRlnUseNetworkRequest
    of lcGetFeeState: getFeeState*: LezRlnGetFeeStateRequest
    of lcCheckRegistry: checkRegistry*: LezRlnCheckRegistryRequest

  ShimReply* = object ## what `lcn_shim_reply` is given
    ok*: int32
    text*: string

func noClient*(why: string, target = LezModuleName): ShimReply =
  ## The SDK's text for a call with no client (provider.rs:110-112 matches its start).
  ShimReply(
    ok: ReplyNoClient, text: "Failed to create protocol client for " & target & ": " & why
  )

proc str(args: JsonNode, i: int): Result[string, string] =
  let a = args[i]
  if a.kind != JString:
    return err("argument " & $i & " is not a string")
  ok(a.getStr)

proc decodeCall*(meth: string, argsJson: string): Result[LezCall, string] =
  ## The crate's call `meth(argsJson)` as a typed request of lez_rln_module's contract.
  var kind: LezCallKind
  var known = false
  for k in LezCallKind:
    if $k == meth:
      kind = k
      known = true
  if not known:
    return err("lez_rln_module has no method " & meth)
  let args =
    try:
      parseJson(argsJson)
    except CatchableError:
      return err("the arguments are not JSON")
  if args.kind != JArray:
    return err("the arguments are not a JSON array")
  let arity =
    case kind
    of lcWalletStatus, lcGetFeeState: 0
    of lcGetValidRoots, lcGetNativeBalance, lcGetRegistryBounds, lcUseNetwork,
        lcCheckRegistry: 1
    of lcGetMerkleProofs, lcGetMembership: 2
    of lcRegisterMember: 4
  if args.len != arity:
    return err(meth & " takes " & $arity & " arguments, not " & $args.len)
  case kind
  of lcGetValidRoots:
    ok(
      LezCall(
        kind: lcGetValidRoots,
        getValidRoots: LezRlnGetValidRootsRequest(rln_account_id_hex: ?str(args, 0)),
      )
    )
  of lcGetMerkleProofs:
    ok(
      LezCall(
        kind: lcGetMerkleProofs,
        getMerkleProofs: LezRlnGetMerkleProofsRequest(
          config_account_id: ?str(args, 0), leaf_indices_json: ?str(args, 1)
        ),
      )
    )
  of lcRegisterMember:
    let r = args[3]
    if r.kind != JInt:
      return err("argument 3 is not an integer")
    ok(
      LezCall(
        kind: lcRegisterMember,
        registerMember: LezRlnRegisterMemberRequest(
          config_account_id: ?str(args, 0),
          payer_account_id: ?str(args, 1),
          id_commitment_hex: ?str(args, 2),
          rate_limit: r.getBiggestInt.int64,
        ),
      )
    )
  of lcGetNativeBalance:
    ok(
      LezCall(
        kind: lcGetNativeBalance,
        getNativeBalance: LezRlnGetNativeBalanceRequest(account_id: ?str(args, 0)),
      )
    )
  of lcGetMembership:
    ok(
      LezCall(
        kind: lcGetMembership,
        getMembership: LezRlnGetMembershipRequest(
          config_account_id: ?str(args, 0), id_commitment_hex: ?str(args, 1)
        ),
      )
    )
  of lcGetRegistryBounds:
    ok(
      LezCall(
        kind: lcGetRegistryBounds,
        getRegistryBounds:
          LezRlnGetRegistryBoundsRequest(config_account_id: ?str(args, 0)),
      )
    )
  of lcWalletStatus:
    ok(LezCall(kind: lcWalletStatus, walletStatus: LezRlnWalletStatusRequest()))
  of lcUseNetwork:
    ok(LezCall(kind: lcUseNetwork, useNetwork: LezRlnUseNetworkRequest(reference: ?str(args, 0))))
  of lcGetFeeState:
    ok(LezCall(kind: lcGetFeeState, getFeeState: LezRlnGetFeeStateRequest()))
  of lcCheckRegistry:
    ok(
      LezCall(
        kind: lcCheckRegistry,
        checkRegistry: LezRlnCheckRegistryRequest(config_account_id: ?str(args, 0)),
      )
    )

func refusalName(k: LezRlnFailureCodeKind): string =
  ## `register_member`'s refusal kinds, as the sibling writes them (lib.rs at d9f8b3d5).
  case k
  of LezRlnFailureCodeKind.Invalid_commitment: "invalid_commitment"
  of LezRlnFailureCodeKind.Invalid_rate_limit: "invalid_rate_limit"
  of LezRlnFailureCodeKind.Registry_full: "registry_full"
  of LezRlnFailureCodeKind.Tree_full: "tree_full"
  of LezRlnFailureCodeKind.Insufficient_balance: "insufficient_balance"
  of LezRlnFailureCodeKind.Failed, LezRlnFailureCodeKind.Too_large,
      LezRlnFailureCodeKind.Stopping: ""

proc siblingText*(f: LezRlnFailure): string =
  ## The sibling's own reply for a failure: "" or its refusal object.
  let name = refusalName(f.code.kind)
  if name.len == 0:
    return ""
  let reason = f.detail.get("")
  $(%*{"error": (if reason.len == 0: name else: name & ": " & reason)})

proc shimReplyOf*[R](
    outcome: Result[R, InvocationFailure]
): ShimReply =
  ## lez_rln_module's typed response as the reply the crate's client takes.
  if outcome.isErr:
    let f = outcome.error
    return ShimReply(ok: ReplyError, text: $f.code & ": " & f.message.get(""))
  let r = outcome.get
  if r.kind == typeof(r.kind).Map_value:
    ShimReply(ok: ReplyOk, text: $(%r.arm_Map_value.value))
  else:
    ShimReply(ok: ReplyOk, text: $(%siblingText(r.arm_Map_failure.failure)))
