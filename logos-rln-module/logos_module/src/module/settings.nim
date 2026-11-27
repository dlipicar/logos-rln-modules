## rln_module's configuration (plan §3.6; DECISIONS G542): the typed configuration checked and
## turned into the crate's `start` configuration (liblogos_rln_module.lidl's
## `start(config_json)` at d9f8b3d5), and the crate's one environment variable. Pure, so the
## implementation suite tests it alone.

{.push raises: [], gcsafe.}

import std/[json, os, strutils]
import pkg/results

import ../../generated/rln_module_configuration_types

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
    startConfig*: string ## the crate's `start` configuration, JSON
    provision*: bool
    logLevel*: LogLevel

const
  DefaultLogLevel* = llWarn
  ## The crate's environment: the switch that turns its keystore auto-unlock off, read as
  ## present or not (keychain.rs:186-197). Q7 (a) keeps auto-unlock on, so a value set for it
  ## is refused rather than obeyed or ignored.
  CrateEnvironment* = ["LOGOS_RLN_DISABLE_AUTO_UNLOCK"]

proc settingsOf*(config: RlnConfiguration): Result[Settings, string] =
  ## The crate's `start` configuration from the typed one. A zero is refused where the crate
  ## would silently read it as "unset" (lib.rs:1107-1124).
  if config.epoch_size_sec == 0:
    return err("epoch_size_sec is 0")
  var c = %*{"epoch_size_sec": config.epoch_size_sec, "provision": config.provision}
  if config.max_epoch_gap.isSome:
    if config.max_epoch_gap.get == 0:
      return err("max_epoch_gap is 0")
    c["max_epoch_gap"] = %config.max_epoch_gap.get
  if config.rate_limit.isSome:
    if config.rate_limit.get == 0:
      return err("rate_limit is 0")
    c["rate_limit"] = %config.rate_limit.get
  var registries = newJArray()
  for r in config.registries.get(@[]):
    if r.registry_id.strip.len == 0:
      return err("a registry_id is empty")
    var e = %*{"registry_id": r.registry_id}
    if r.epoch_size_sec.isSome:
      if r.epoch_size_sec.get == 0:
        return err("the epoch_size_sec of " & r.registry_id & " is 0")
      e["epoch_size_sec"] = %r.epoch_size_sec.get
    if r.max_epoch_gap.isSome:
      if r.max_epoch_gap.get == 0:
        return err("the max_epoch_gap of " & r.registry_id & " is 0")
      e["max_epoch_gap"] = %r.max_epoch_gap.get
    registries.add e
  c["registries"] = registries
  var s =
    Settings(startConfig: $c, provision: config.provision, logLevel: DefaultLogLevel)
  if config.log.isSome and config.log.get.level.isSome:
    s.logLevel =
      case config.log.get.level.get.kind
      of RlnConfigLogLevelKind.Trace: llTrace
      of RlnConfigLogLevelKind.Debug: llDebug
      of RlnConfigLogLevelKind.Info: llInfo
      of RlnConfigLogLevelKind.Notice: llNotice
      of RlnConfigLogLevelKind.Warn: llWarn
      of RlnConfigLogLevelKind.Error: llError
      of RlnConfigLogLevelKind.Fatal: llFatal
      of RlnConfigLogLevelKind.None: llNone
  ok(s)

func registryCanonical*(raw: string): string =
  ## The form the crate lists a registry id in after `start` (registry_id.rs `parse`): a
  ## `logos` id's reference and account lowercased, the account without its `0x`; any other id
  ## as written, trimmed. It only canonicalizes; whether the id is valid is the crate's to say.
  let s = raw.strip
  let parts = s.split(':')
  if parts.len != 3 or parts[0] != "logos":
    return s
  var account = parts[2].strip
  if account.startsWith("0x") or account.startsWith("0X"):
    account = account[2 .. ^1]
  "logos:" & parts[1].toLowerAscii & ":" & account.toLowerAscii

proc crateEnvironmentSet*(): Opt[string] =
  ## The first of the crate's variables present in the environment, empty or not, if any.
  for name in CrateEnvironment:
    if existsEnv(name):
      return Opt.some(name)
  Opt.none(string)
