# rln_module's library: the Nim module (src/) over the crate's static library (crate.nix).
# As lez_rln_module's (N-5d.3), without a `wallet_ffi`: the rln crate links nothing but the
# system, and reaches the chain through lez_rln_module over a route (src/module/lezroute.nim).
#
# The Nim dependencies are logos_module/nimble.lock's: the closure of core f01756e's SDK,
# copied from lez_rln_module's lock with no re-solve. nimble-deps.json adds each one's content
# hash, and core's reader (`nix/nimble-deps.nix`) fails evaluation when the two disagree.
#
# The source is the repository's tree, cut down to logos_module/ and lez_rln_module's
# contract (`../../logos-lez-rln-module/logos_module/lez_rln_module.cddl`): the route to it
# recomputes its root from that text, and generated/lez_rln_module_calls.nim is checked
# against it. The build runs in logos_module/ (`sourceRoot`).
#
# The library is a deployment build, its flags stated here:
# - release, orc [IMPL], as lez_rln_module's;
# - not strict: no `-d:lcnKitStrictDestroy` (G438);
# - `-d:noSignalHandler` and `--import:logos_sdk/base/hostsignals` (G340);
# - the kit's export list (Darwin) or version script (Linux), and its own `NimMain` prefix,
#   `liblogos_rln_module`; on Linux `-z defs`, so a symbol nothing provides fails the build
#   rather than the Runtime's RTLD_NOW load;
# - the crate's static library and what it needs from the system.
#
# The build checks, before it compiles, that generated/ is what this core's lcn-gen writes
# from the two contracts, and runs `lcn-gen lint-callbacks` over src/, generated/ and tools/
# (G464-G467); after it, that the output holds neither core's strict-destroy marker nor its
# test-hook marker (G438).
{
  pkgs,
  logosSdkCommon,
  logosSdk,
  # nix/crate.nix's static library.
  crate,
  # The repository's files the library needs, rooted at the repository; the second adds
  # tests/.
  libSrc,
  testSrc,
}:
let
  lib = pkgs.lib;
  hostPlatform = pkgs.stdenv.hostPlatform;
  isDarwin = hostPlatform.isDarwin;
  nim = pkgs.nim-2_2;
  lcnGen = lib.getExe logosSdk.packages.${hostPlatform.system}.lcn-gen;
  deps = import "${logosSdkCommon}/nix/nimble-deps.nix" {
    inherit (pkgs) lib fetchgit;
    lockFile = ../nimble.lock;
    hashesFile = ./nimble-deps.json;
  };
  nimDerivation = pkgs.callPackage "${logosSdkCommon}/nix/nim-derivation.nix" { inherit nim deps; };
  # Where the build runs inside the unpacked tree.
  sourceRoot = "source/logos-rln-module/logos_module";
  lezContract = "../../logos-lez-rln-module/logos_module/lez_rln_module.cddl";
  ext = if isDarwin then "dylib" else "so";
  libName = "liblogos_rln_module.${ext}";
  exportsFlag =
    if isDarwin then
      "--passL:-Wl,-exported_symbols_list,generated/rln_module_kit.exports"
    else
      "--passL:-Wl,--version-script=generated/rln_module_kit.map";
  # What the crate's static library needs from the system (S5's link, plan §7.2e).
  systemLibs =
    if isDarwin then
      "--passL:-lSystem --passL:-lc --passL:-lm --passL:-framework --passL:Security --passL:-framework --passL:CoreFoundation"
    else
      "--passL:-lgcc_s --passL:-lutil --passL:-lrt --passL:-lpthread --passL:-lm --passL:-ldl --passL:-lc";
  crateFlags = "--passL:${crate}/lib/libliblogos_rln_module.a ${systemLibs}";
  definesLink = lib.optionalString hostPlatform.isLinux "--passL:-Wl,-z,defs";
  extraPaths = ''
    echo '--path:"${logosSdkCommon}"' >> nimble.paths
    echo '--path:"${logosSdk}"' >> nimble.paths
  '';

  package = nimDerivation {
    pname = "rln-module";
    # [IMPL] rln_module's own version (src/rln_module.nim, `ModuleVersion`).
    version = "0.1.0";
    src = libSrc;
    inherit sourceRoot;
    buildPhase = ''
      runHook preBuild
      ${lcnGen} kit --confined --async-api \
        --configuration:rln_module_configuration.cddl \
        --configuration-root:rln.configuration --out:$TMPDIR/generated \
        rln_module.cddl
      ${lcnGen} calls --out:$TMPDIR/generated ${lezContract}
      if ! diff -r $TMPDIR/generated generated; then
        echo "generated/ is not what this core's lcn-gen writes: regenerate it" >&2
        exit 1
      fi
      ${lcnGen} lint-callbacks --self-test
      ${lcnGen} lint-callbacks src generated tools
      ${extraPaths}
      mkdir -p build
      nim c --hints:off --mm:orc -d:release -d:noSignalHandler \
        --import:logos_sdk_common/base/hostsignals \
        ${exportsFlag} ${crateFlags} ${definesLink} \
        --app:lib --nimMainPrefix:liblogos_rln_module \
        --nimcache:$TMPDIR/nimcache-library -o:build/${libName} \
        src/rln_module.nim
      nim c -r --hints:off --mm:orc -d:release \
        --nimcache:$TMPDIR/nimcache-declaration -o:$TMPDIR/declaration \
        tools/declaration.nim \
        rln_module_configuration.cddl build/configuration-declaration.cbor
      runHook postBuild
    '';
    installPhase = ''
      runHook preInstall
      install -Dm755 build/${libName} $out/lib/${libName}
    ''
    + lib.optionalString isDarwin ''
      install_name_tool -id $out/lib/${libName} $out/lib/${libName}
    ''
    + ''
      install -Dm644 build/configuration-declaration.cbor $out/configuration-declaration.cbor
      install -Dm644 rln_module.cddl $out/rln_module.cddl
      install -Dm644 rln_module_configuration.cddl $out/rln_module_configuration.cddl
      # [DECISIONS G438] A deployment build: no strict-destroy kit, no test hooks.
      for marker in LCN_KIT_STRICT_DESTROY_BUILD LCN_TEST_HOOKS_BUILD; do
        if grep -rlaF "$marker" $out; then
          echo "the package holds $marker" >&2
          exit 1
        fi
      done
      runHook postInstall
    '';
    meta.description = "rln_module: RLN membership management as a Logos Core module";
  };

  # The suites (plan §8): every tests/test_*.nim under each memory manager, as the merge gate
  # asks (orc, refc, orc-release). The contract suites drive the library at `RLN_LIBRARY`,
  # by path, the one parameter another build is named by; the implementation suites link the
  # module's procedures. On macOS each suite refuses to run unless its effective user is a
  # Nix build user (tests/support/keychainguard.nim): the crate's keychain backend runs the
  # real `/usr/bin/security`.
  # Loopback only: nothing reaches the LAN.
  testFiles = lib.filter (f: lib.hasPrefix "test_" f && lib.hasSuffix ".nim" f) (
    builtins.attrNames (builtins.readDir ../tests)
  );
  # A contract suite (test_contract_*) links nothing of the module: it loads the library by
  # path. An implementation suite (test_impl_*) links the crate.
  linkFor =
    file:
    if lib.hasPrefix "test_impl_" file then
      crateFlags
    else if lib.hasPrefix "test_contract_" file then
      ""
    else
      throw "tests/${file}: a suite is test_contract_* or test_impl_*";
  modes = {
    orc = "--mm:orc";
    refc = "--mm:refc";
    orc-release = "--mm:orc -d:release";
  };
  checks = lib.listToAttrs (
    lib.concatMap (
      file:
      lib.mapAttrsToList (
        mode: flags:
        let
          name = "rln-module-${lib.removeSuffix ".nim" file}-${mode}";
        in
        lib.nameValuePair name (nimDerivation {
          inherit name sourceRoot;
          src = testSrc;
          buildPhase = ''
            runHook preBuild
            ${extraPaths}
            export RLN_LIBRARY=${package}/lib/${libName}
            export RLN_CONTRACT=${package}/rln_module.cddl
            export HOME=$TMPDIR
            nim c -r --hints:off ${flags} ${linkFor file} \
              --nimcache:$TMPDIR/nimcache --outdir:$TMPDIR/out tests/${file}
            runHook postBuild
          '';
        })
      ) modes
    ) testFiles
  );

  # A `nimble.paths` for a checkout, `nix build …#dev-paths`, copied to logos_module/: the
  # locked packages and the SDK from the store, as the package uses them. No Nimble run.
  devPaths = pkgs.runCommand "rln-module-nimble-paths" { } (
    ''
      echo '--noNimblePath' > $out
      echo '--path:"${logosSdkCommon}"' >> $out
      echo '--path:"${logosSdk}"' >> $out
    ''
    + lib.concatMapStrings (dep: ''
      srcDir=$(sed -nE 's/^[[:space:]]*srcDir[[:space:]]*=[[:space:]]*"([^"]*)".*/\1/p' \
        ${dep.src}/*.nimble | head -1)
      echo "--path:\"${dep.src}''${srcDir:+/$srcDir}\"" >> $out
    '') (lib.attrValues deps)
  );
in
{
  inherit package checks devPaths;
}
