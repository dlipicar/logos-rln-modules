## lez_rln_module's public-send test, the module's part (public-send.sh runs it) [IMPL]. The
## real library, loaded by path and driven as a Module Host drives it (core's bypath), against
## a local LEZ sequencer whose genesis funds the test's own account:
##
## 1. the module comes up on a fresh state directory and its wallet is `ready`, with its payer;
## 2. the payer holds 0, then the driver (LEZ's wallet_ffi) sends `amount` from the test account
##    to it, and `get_native_balance` shows exactly that;
## 3. `get_fee_state` answers, `check_registry` answers `not_deployed` and `register_member` its
##    typed `failed`: no registry is deployed on this chain;
## 4. after that refusal the payer's balance is unchanged;
## 5. the module stops, and its wallet home is 0700 with every file 0600.
##
## Prints the payer's hex id on the line `payer <hex>` for the script's step 4b.
## Usage: public_send <library> <contract dir> <sequencer url> <state dir> <driver>
##          <driver home> <test account hex> <amount>

import std/[json, monotimes, os, osproc, posix, strutils, times]
import results
import logos_sdk_common/commitment
import logos_sdk_common/iface/accept
import logos_sdk_common/contracts/rc_types
import logos_sdk_common/testing/[bypath, kitruntime]
import lez_rln_module_types, lez_rln_module_configuration_types

proc die(msg: string) {.noreturn.} =
  echo "FAIL ", msg
  quit(1)

proc pass(msg: string) =
  echo "PASS ", msg

if paramCount() != 8:
  die(
    "usage: public_send <library> <contract dir> <url> <state dir> <driver> <driver home> <account hex> <amount>"
  )
let
  libPath = paramStr(1)
  contractDir = paramStr(2)
  url = paramStr(3)
  dir = paramStr(4)
  driver = paramStr(5)
  driverHome = paramStr(6)
  account = paramStr(7)
  amount = paramStr(8)
  registry = repeat("0", 64)

createDir(dir)
doAssert posix.chmod(dir.cstring, Mode(0o700)) == 0

let doc = readFile(contractDir / "lez_rln_module_configuration.cddl")
let m = acceptContractSet(doc).get.primary.model
let input0 = encode(
  LogosNSModuleConfigurationConfigurationInput(
    schema_commitment: LogosNSModuleConfigurationSchemaCommitment(
      schema_root: @(schemaRoot(m)),
      schema_subtree_root: @(declarationRoot(m, m.find("lez_rln.configuration").get)),
    ),
    value: encode(LezRlnConfiguration(sequencer_url: Opt.some(url))).get,
    value_revision: 1,
  )
).get

let lib = load(libPath, "lez_rln_module")
let s =
  lib.start(input(stateDir = cstring(dir), configuration = input0), deadlineMs = 90_000)
if s.isErr:
  die("init: " & $s.error.code & " " & s.error.message.get(""))
var inst = s.get

type Answer = object
  ok: bool
  text: string ## the value, or the failure's code and detail

proc answer(o: bypath.Outcome, R: typedesc): Answer =
  if o.code != ecOk:
    die("call: " & $o.code & " " & o.message)
  let r = R.decode(o.response).get
  if r.kind == typeof(r.kind).Map_value:
    Answer(ok: true, text: r.arm_Map_value.value)
  else:
    let f = r.arm_Map_failure.failure
    Answer(ok: false, text: $f.code.kind & " " & f.detail.get(""))

proc status(): JsonNode =
  let a = inst.call("wallet_status", encode(LezRlnWalletStatusRequest()).get).answer(
      LezRlnWalletStatusResponse
    )
  if not a.ok:
    die("wallet_status: " & a.text)
  parseJson(a.text)

proc balance(): string =
  let a = inst
    .call(
      "get_native_balance", encode(LezRlnGetNativeBalanceRequest(account_id: "")).get
    )
    .answer(LezRlnGetNativeBalanceResponse)
  if not a.ok:
    die("get_native_balance: " & a.text)
  parseJson(a.text)["balance"].getStr

# 1. Ready, with a payer.
let t0 = getMonoTime()
var st = status()
while st["state"].getStr == "pending" and (getMonoTime() - t0).inSeconds < 120:
  sleep(1000)
  st = status()
if st["state"].getStr != "ready":
  die("the wallet is not ready: " & $st)
let payer = st["payer"].getStr
if payer.len != 64:
  die("payer: " & payer)
echo "payer ", payer
pass("1: ready after " & $(getMonoTime() - t0).inSeconds & " s, payer " & payer)

# 2. Funded by a public transfer.
let before = balance()
if before != "0":
  die("the fresh payer holds " & before)
let sent =
  execCmdEx(quoteShellCommand([driver, "send", driverHome, account, payer, amount]))
if sent.exitCode != 0:
  die("driver send: " & sent.output)
let t1 = getMonoTime()
var now = balance()
while now != amount and (getMonoTime() - t1).inSeconds < 60:
  sleep(1000)
  now = balance()
if now != amount:
  die("the payer holds " & now & ", not " & amount)
pass(
  "2: the payer holds " & now & " after " & $(getMonoTime() - t1).inSeconds &
    " s (driver: " & sent.output.strip.splitLines[^1] & ")"
)

# 3. The chain answers; no registry is deployed on it.
let fee = inst.call("get_fee_state", encode(LezRlnGetFeeStateRequest()).get).answer(
    LezRlnGetFeeStateResponse
  )
if not fee.ok or parseJson(fee.text).kind != JObject:
  die("get_fee_state: " & fee.text)
let reg = inst
  .call(
    "check_registry",
    encode(LezRlnCheckRegistryRequest(config_account_id: registry)).get,
  )
  .answer(LezRlnCheckRegistryResponse)
if not reg.ok or parseJson(reg.text)["status"].getStr != "not_deployed":
  die("check_registry: " & reg.text)
let rm = inst
  .call(
    "register_member",
    encode(
      LezRlnRegisterMemberRequest(
        config_account_id: registry,
        payer_account_id: "",
        id_commitment_hex: repeat("0", 63) & "1",
        rate_limit: 1,
      )
    ).get,
  )
  .answer(LezRlnRegisterMemberResponse)
if rm.ok or not rm.text.startsWith($LezRlnFailureCodeKind.Failed):
  die("register_member: " & $rm)
pass(
  "3: get_fee_state answers, check_registry not_deployed, register_member " & rm.text
)

# 4. Nothing was spent.
sleep(3000) # three blocks
let after = balance()
if after != amount:
  die("after register_member's refusal the payer holds " & after & ", not " & amount)
pass("4: the payer still holds " & after)

# 5. Stopped; the home's modes.
inst.stop()
let home = dir / "wallet-home"
proc modeOf(p: string): int =
  var info: Stat
  doAssert posix.lstat(p.cstring, info) == 0, p
  int(info.st_mode) and 0o777

if modeOf(home) != 0o700:
  die("wallet-home is " & toOct(modeOf(home), 4))
var files: seq[string]
for kind, p in walkDir(home):
  if kind == pcFile:
    if modeOf(p) != 0o600:
      die(p.extractFilename & " is " & toOct(modeOf(p), 4))
    files.add p.extractFilename
pass("5: stopped; wallet-home 0700, 0600: " & files.join(", "))
