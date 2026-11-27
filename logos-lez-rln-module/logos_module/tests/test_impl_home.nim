## lez_rln_module's implementation suite: the configuration and the wallet home
## (src/module/home.nim; plan §3.6, G542, L11, L15) [IMPL]. Files under the test's own
## temporary directory, outside the repository (G435).

import std/[json, os, posix, tempfiles]
import unittest2
import pkg/results
import ../generated/lez_rln_module_configuration_types
import ../src/module/home

proc config(url = Opt.none(string), network = Opt.none(string)): LezRlnConfiguration =
  LezRlnConfiguration(sequencer_url: url, network: network)

proc modeOf(path: string): int =
  var st: Stat
  doAssert posix.lstat(path.cstring, st) == 0, path
  int(st.st_mode) and 0o777

proc stateDir(): string =
  result = createTempDir("lez-rln-home-", "")
  doAssert posix.chmod(result.cstring, Mode(0o700)) == 0

const Url = "http://127.0.0.1:3040"

suite "lez_rln_module configuration (plan §3.6) [IMPL]":
  test "nothing configured: no sequencer, no network, the warn level":
    let s = settingsOf(config()).get
    check s.sequencerUrl.isNone and s.network.isNone and s.logLevel == llWarn

  test "an http or https sequencer_url":
    check settingsOf(config(Opt.some(Url))).get.sequencerUrl == Opt.some(Url)
    check settingsOf(config(Opt.some("https://zone.example/rpc"))).isOk
    for bad in [
      "ftp://x.example", "http://", "127.0.0.1:3040", "http://a b", "http://a\"b"
    ]:
      checkpoint bad
      check settingsOf(config(Opt.some(bad))).isErr

  test "network needs sequencer_url and is a lowercase CAIP-2 reference":
    check settingsOf(config(network = Opt.some("devnet"))).isErr
    check settingsOf(config(Opt.some(Url), Opt.some("lez-devnet_1"))).get.network ==
      Opt.some("lez-devnet_1")
    for bad in ["Devnet", "dev net", "", "a/b"]:
      checkpoint bad
      check settingsOf(config(Opt.some(Url), Opt.some(bad))).isErr

  test "every log level maps to its own":
    for (kind, level) in [
      (LezRlnConfigLogLevelKind.Trace, llTrace),
      (LezRlnConfigLogLevelKind.Debug, llDebug),
      (LezRlnConfigLogLevelKind.Info, llInfo),
      (LezRlnConfigLogLevelKind.Notice, llNotice),
      (LezRlnConfigLogLevelKind.Warn, llWarn),
      (LezRlnConfigLogLevelKind.Error, llError),
      (LezRlnConfigLogLevelKind.Fatal, llFatal),
      (LezRlnConfigLogLevelKind.None, llNone),
    ]:
      var c = config()
      c.log =
        Opt.some(LezRlnConfigLog(level: Opt.some(LezRlnConfigLogLevel(kind: kind))))
      check settingsOf(c).get.logLevel == level

  test "L11: each of the crate's five variables is seen when set, and only when non-empty":
    for name in CrateEnvironment:
      checkpoint name
      check crateEnvironmentSet().isNone
      putEnv(name, "  ")
      check crateEnvironmentSet().isNone
      putEnv(name, "x")
      check crateEnvironmentSet() == Opt.some(name)
      delEnv(name)

suite "lez_rln_module wallet home (G542, L15) [IMPL]":
  test "a fresh home: 0700, wallet_config.json 0600 in the crate's shape, the marker 0600":
    let d = stateDir()
    let s = settingsOf(config(Opt.some(Url), Opt.some("devnet"))).get
    let home = prepareHome(d, s).get
    check home == d / HomeDir
    check modeOf(home) == 0o700
    check modeOf(home / ConfigFile) == 0o600
    check modeOf(home / NetworkFile) == 0o600
    let doc = parseFile(home / ConfigFile)
    check doc["gas_limit"].getInt == 10_000_000
    check sequencerOf(doc) == Url
    check doc["sequencers"][0]["sequencer_addr"].getStr == Url
    check parseFile(home / NetworkFile) == %*{"network": "devnet", "source": "env"}
    check not fileExists(home / (ConfigFile & ".lcn-tmp"))
    removeDir(d)

  test "a second start with the same settings adopts the home and writes nothing":
    let d = stateDir()
    let s = settingsOf(config(Opt.some(Url), Opt.some("devnet"))).get
    let home = prepareHome(d, s).get
    let before = readFile(home / ConfigFile)
    check prepareHome(d, s).get == home
    check readFile(home / ConfigFile) == before
    removeDir(d)

  test "a home is never re-pointed: another sequencer or network fails":
    let d = stateDir()
    discard
      prepareHome(d, settingsOf(config(Opt.some(Url), Opt.some("devnet"))).get).get
    let other = prepareHome(d, settingsOf(config(Opt.some("http://127.0.0.1:9"))).get)
    check other.isErr
    let net = prepareHome(d, settingsOf(config(Opt.some(Url), Opt.some("testnet"))).get)
    check net.isErr
    removeDir(d)

  test "an operator's home in another shape is read for its sequencer":
    let d = stateDir()
    createDir(d / HomeDir)
    writeFile(d / HomeDir / ConfigFile, $(%*{"sequencer_addr": Url}))
    check prepareHome(d, settingsOf(config(Opt.some(Url))).get).isOk
    removeDir(d)

  test "nothing configured: the home is made, no file is written":
    let d = stateDir()
    let home = prepareHome(d, settingsOf(config()).get).get
    check dirExists(home) and modeOf(home) == 0o700
    check not fileExists(home / ConfigFile) and not fileExists(home / NetworkFile)
    removeDir(d)

  test "L15: loose modes in an existing home are tightened; a link is not followed":
    let d = stateDir()
    let home = d / HomeDir
    createDir(home)
    createDir(home / "sub")
    writeFile(home / "storage.json", "{}")
    writeFile(home / "sub" / "key", "k")
    writeFile(d / "outside", "o")
    check posix.chmod(home.cstring, Mode(0o755)) == 0
    check posix.chmod((home / "sub").cstring, Mode(0o755)) == 0
    check posix.chmod((home / "storage.json").cstring, Mode(0o644)) == 0
    check posix.chmod((home / "sub" / "key").cstring, Mode(0o640)) == 0
    check posix.chmod((d / "outside").cstring, Mode(0o644)) == 0
    createSymlink(d / "outside", home / "link")
    discard prepareHome(d, settingsOf(config()).get).get
    check modeOf(home) == 0o700
    check modeOf(home / "sub") == 0o700
    check modeOf(home / "storage.json") == 0o600
    check modeOf(home / "sub" / "key") == 0o600
    check modeOf(d / "outside") == 0o644
    removeDir(d)

  test "the process mask is 077 after the home is prepared, so the wallet's own files are 0600":
    let d = stateDir()
    discard prepareHome(d, settingsOf(config()).get).get
    writeFile(d / HomeDir / "later.json", "{}")
    check modeOf(d / HomeDir / "later.json") == 0o600
    removeDir(d)
