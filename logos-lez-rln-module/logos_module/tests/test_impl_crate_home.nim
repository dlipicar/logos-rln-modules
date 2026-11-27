## lez_rln_module's implementation suite: our wallet home writer against the crate's own
## provisioning (G542's amendment, planning's condition 1 of 2026-11-27) [IMPL].
##
## `wallet_config_json` (wallet.rs:1159) is private, so the crate writes its file here the way
## it does for a home it provisions itself: `LEZ_RLN_SEQUENCER` and `LEZ_RLN_NETWORK` set in
## this test's own process, no `wallet_config.json` yet, and the crate started through the
## scaffold (wallet.rs:427 `plan_home`, :493 `provision_home`). The module itself refuses those
## variables (L11); setting them here, in a test process, only makes the crate write.
## Our `prepareHome` writes another home from the same settings. The two are compared as
## JSON. Linked with the stub `wallet_ffi`, so the crate's wallet never opens. One start per
## process, so this is a suite of its own.

import std/[json, monotimes, os, posix, tempfiles, times]
import unittest2
import pkg/results
import ../src/module/home

proc lcnProviderInit(
  modulePath, instanceId, persistencePath: cstring,
  post, poster, callback: pointer,
  fastWorkers, generalWorkers, readyTimeoutMs: cint,
): cint {.importc: "lcn_provider_init", cdecl.}

proc lcnProviderShutdown(waitMs: cint): cint {.importc: "lcn_provider_shutdown", cdecl.}

var posterToken: int

proc testPost(
    poster: pointer, fn: pointer, payload: pointer
) {.cdecl, gcsafe, raises: [].} =
  discard # no call is dispatched here, so nothing is posted

proc testCallback(payload: pointer) {.cdecl, gcsafe, raises: [].} =
  discard

proc waitFile(path: string, ms: int): bool =
  let deadline = getMonoTime() + initDuration(milliseconds = ms)
  while not fileExists(path):
    if getMonoTime() > deadline:
      return false
    sleep(10)
  true

proc scratch(prefix: string): string =
  result = createTempDir(prefix, "")
  doAssert posix.chmod(result.cstring, Mode(0o700)) == 0

const
  Url = "http://127.0.0.1:3040"
  Network = "devnet"

suite "lez_rln_module wallet home: ours is the crate's (G542 amendment) [IMPL]":
  let crateState = scratch("lez-rln-crate-home-")
  let ourState = scratch("lez-rln-our-home-")

  test "the crate's own provisioning and ours write the same two files":
    for name in CrateEnvironment:
      delEnv(name)
    putEnv("LEZ_RLN_SEQUENCER", Url)
    putEnv("LEZ_RLN_NETWORK", Network)
    check lcnProviderInit(
      "",
      "",
      crateState.cstring,
      cast[pointer](testPost),
      addr posterToken,
      cast[pointer](testCallback),
      1,
      1,
      10_000,
    ) == 0
    let crateHome = crateState / HomeDir
    # The crate writes network.json, then wallet_config.json, each renamed into place.
    check waitFile(crateHome / ConfigFile, 10_000)
    delEnv("LEZ_RLN_SEQUENCER")
    delEnv("LEZ_RLN_NETWORK")

    let s = Settings(
      sequencerUrl: Opt.some(Url), network: Opt.some(Network), logLevel: llWarn
    )
    let ourHome = prepareHome(ourState, s).get
    let theirs = parseFile(crateHome / ConfigFile)
    let ours = parseFile(ourHome / ConfigFile)
    checkpoint "crate: " & $theirs
    checkpoint "ours:  " & $ours
    check theirs == ours
    check theirs["gas_limit"].getInt == 10_000_000
    check parseFile(crateHome / NetworkFile) == parseFile(ourHome / NetworkFile)

  discard lcnProviderShutdown(200)
  removeDir(ourState)
