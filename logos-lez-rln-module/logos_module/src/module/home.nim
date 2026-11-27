## The configuration and the wallet home (plan §3.6; DECISIONS G542; L11, L15).
##
## The crate resolves its wallet home from `instance_persistence_path` (the state directory)
## as `<state_dir>/wallet-home` and adopts a home whose `wallet_config.json` exists, as it
## stands (wallet.rs:427-455, 814-839 at logos-rln-modules d9f8b3d5). So `_init`, before the
## wallet's first use:
## - sets the process's file mask to 077, so every file the wallet makes afterwards
##   (`storage.json`, its keys in plaintext) is 0600 (L15; the module is alone in its
##   process, G539);
## - makes the home 0700, and sets any of its files with group or other bits to 0600 (an
##   earlier run, a restored backup, a default Mac umask);
## - writes `wallet_config.json` from `sequencer_url`, in the crate's own provisioning shape
##   (wallet.rs:1159-1177: the five fields the wallet requires, the 10 M gas limit a
##   registration needs, one sequencer), and `network.json` from `network` (the crate's
##   marker for a labelled sequencer, `"source":"env"`). Never over an existing file: a home
##   is never re-pointed, so a configuration that names another sequencer or network fails.
##
## The crate also reads five environment variables (L11). The Module Host's allow-list
## keeps them out; `_init` refuses to start when one is set anyway, since each would
## override the configured home, chain or payer.

{.push raises: [], gcsafe.}

import std/[json, os, posix, strutils]
import pkg/results
import ../../generated/lez_rln_module_configuration_types

type
  LogLevel* = enum
    llTrace = "trace"
    llDebug = "debug"
    llInfo = "info"
    llNotice = "notice"
    llWarn = "warn"
    llError = "error"
    llFatal = "fatal"
    llNone = "none"

  Settings* = object
    sequencerUrl*: Opt[string]
    network*: Opt[string]
    logLevel*: LogLevel

const
  HomeDir* = "wallet-home"
  ConfigFile* = "wallet_config.json"
  NetworkFile* = "network.json"
  GasLimit* = 10_000_000 ## the crate's GAS_LIMIT (wallet.rs:103)
  DefaultLogLevel* = llWarn
  ## The crate's environment (wallet.rs:54-85, lib.rs:403).
  CrateEnvironment* = [
    "LEE_WALLET_HOME_DIR", "LEZ_RLN_SEQUENCER", "LEZ_RLN_NETWORK", "LEZ_RLN_PAYER",
    "LEZ_RLN_PAYER_KEY",
  ]

func validUrl(url: string): bool =
  if not (url.startsWith("http://") or url.startsWith("https://")):
    return false
  let rest = url[(url.find("//") + 2) .. ^1]
  if rest.len == 0:
    return false
  for c in url:
    if c <= ' ' or c > '~' or c in {'"', '\\'}:
      return false
  true

func validNetwork(n: string): bool =
  if n.len notin 1 .. 64:
    return false
  for c in n:
    if c notin {'a' .. 'z', '0' .. '9', '-', '_'}:
      return false
  true

proc settingsOf*(config: LezRlnConfiguration): Result[Settings, string] =
  var s = Settings(logLevel: DefaultLogLevel)
  if config.sequencer_url.isSome:
    let url = config.sequencer_url.get
    if not validUrl(url):
      return err("sequencer_url must be an http:// or https:// URL")
    s.sequencerUrl = Opt.some(url)
  if config.network.isSome:
    let n = config.network.get
    if s.sequencerUrl.isNone:
      return err("network names the network of sequencer_url, and needs it")
    if not validNetwork(n):
      return err("network must be a lowercase CAIP-2 reference")
    s.network = Opt.some(n)
  if config.log.isSome and config.log.get.level.isSome:
    let level = config.log.get.level.get
    block:
      s.logLevel =
        case level.kind
        of LezRlnConfigLogLevelKind.Trace: llTrace
        of LezRlnConfigLogLevelKind.Debug: llDebug
        of LezRlnConfigLogLevelKind.Info: llInfo
        of LezRlnConfigLogLevelKind.Notice: llNotice
        of LezRlnConfigLogLevelKind.Warn: llWarn
        of LezRlnConfigLogLevelKind.Error: llError
        of LezRlnConfigLogLevelKind.Fatal: llFatal
        of LezRlnConfigLogLevelKind.None: llNone
  ok(s)

proc crateEnvironmentSet*(): Opt[string] =
  ## The first of the crate's variables set to a non-empty value, if any.
  for name in CrateEnvironment:
    let v = getEnv(name)
    if v.strip.len > 0:
      return Opt.some(name)
  Opt.none(string)

func walletConfigJson*(sequencer: string): string =
  ## wallet.rs:1159-1177's shape, keys in serde_json's order (sorted).
  let doc = %*{
    "gas_limit": GasLimit,
    "multi_sequencer_client_config": {"calibration_limit": 3, "distribution_limit": 1},
    "seq_block_poll_max_amount": 100,
    "seq_poll_max_retries": 10,
    "seq_poll_timeout": "30s",
    "seq_tx_poll_max_blocks": 15,
    "sequencer": {"sequencer_addr": sequencer},
    "sequencer_addr": sequencer,
    "sequencers": [{"sequencer_addr": sequencer}],
  }
  $doc

func networkJson*(network: string): string =
  $(%*{"network": network, "source": "env"})

proc readJson(path: string): Result[JsonNode, string] =
  try:
    ok(parseFile(path))
  except CatchableError as e:
    err(path & ": " & e.msg)

func sequencerOf*(doc: JsonNode): string =
  ## wallet.rs:796-806: `sequencer.sequencer_addr`, then `sequencers[0]`, then the flat field.
  for path in [
    @["sequencer", "sequencer_addr"],
    @["sequencers", "0", "sequencer_addr"],
    @["sequencer_addr"],
  ]:
    var n = doc
    for key in path:
      if n.isNil:
        break
      if n.kind == JArray:
        n = (if n.len > 0: n[0] else: nil)
      elif n.kind == JObject:
        n = n{key}
      else:
        n = nil
    if not n.isNil and n.kind == JString and n.getStr.strip.len > 0:
      return n.getStr.strip
  ""

proc cRename(a, b: cstring): cint {.importc: "rename", header: "<stdio.h>".}

proc writeNew(path, contents: string): Result[void, string] =
  ## A new file, mode 0600 in the call that makes it, written whole and renamed into place.
  let tmp = path & ".lcn-tmp"
  discard posix.unlink(tmp.cstring)
  let fd = posix.open(tmp.cstring, O_WRONLY or O_CREAT or O_EXCL, Mode(0o600))
  if fd < 0:
    return err("create " & tmp & ": " & $strerror(errno))
  var off = 0
  while off < contents.len:
    let n = posix.write(fd, unsafeAddr contents[off], contents.len - off)
    if n <= 0:
      discard posix.close(fd)
      return err("write " & tmp & ": " & $strerror(errno))
    off += n
  if posix.fsync(fd) != 0 or posix.close(fd) != 0:
    return err("close " & tmp & ": " & $strerror(errno))
  if cRename(tmp.cstring, path.cstring) != 0:
    return err("rename " & tmp & ": " & $strerror(errno))
  ok()

proc tighten(path: string, dir: bool): Result[void, string] =
  var st: Stat
  if posix.lstat(path.cstring, st) != 0:
    return err("stat " & path & ": " & $strerror(errno))
  if S_ISLNK(st.st_mode):
    return ok() # a link is not followed
  let want = if dir: 0o700 else: 0o600
  if (int(st.st_mode) and 0o077) != 0 or (dir and (int(st.st_mode) and 0o700) != 0o700):
    if posix.chmod(path.cstring, Mode(want)) != 0:
      return err("chmod " & path & ": " & $strerror(errno))
  ok()

proc tightenTree(dir: string): Result[void, string] =
  ?tighten(dir, true)
  try:
    for kind, path in walkDir(dir):
      case kind
      of pcDir:
        ?tightenTree(path)
      of pcFile:
        ?tighten(path, false)
      of pcLinkToFile, pcLinkToDir:
        discard
  except OSError as e:
    return err("list " & dir & ": " & e.msg)
  ok()

proc prepareHome*(stateDir: string, s: Settings): Result[string, string] =
  ## The wallet home, ready for the crate's bring-up. Returns its path.
  discard posix.umask(Mode(0o077))
  let home = stateDir / HomeDir
  if not dirExists(home):
    if posix.mkdir(home.cstring, Mode(0o700)) != 0 and errno != EEXIST:
      return err("create " & home & ": " & $strerror(errno))
  ?tightenTree(home)
  if s.sequencerUrl.isSome:
    let url = s.sequencerUrl.get
    let cfg = home / ConfigFile
    if fileExists(cfg):
      let doc = ?readJson(cfg)
      let had = sequencerOf(doc)
      if had != url:
        return err(
          "the wallet home is bound to the sequencer " & had & ", not " & url &
            ": a home is never re-pointed"
        )
    else:
      ?writeNew(cfg, walletConfigJson(url))
    if s.network.isSome:
      let n = s.network.get
      let marker = home / NetworkFile
      if fileExists(marker):
        let doc = ?readJson(marker)
        let had = doc{"network"}
        let name = if not had.isNil and had.kind == JString: had.getStr else: ""
        if name != n:
          return err("the wallet home is bound to the network " & name & ", not " & n)
      else:
        ?writeNew(marker, networkJson(n))
  ok(home)
