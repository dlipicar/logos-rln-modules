# lez_rln_module's library: the Nim module (src/) over the crate's static library (crate.nix),
# linked with a `wallet_ffi`, and the stub `wallet_ffi` its contract suites load it with.
#
# The Nim dependencies are logos_module/nimble.lock's: the closure of core f01756e's SDK
# (chronos, results and what they require, unittest2 for the suites), copied from core's lock
# with no re-solve. nimble-deps.json adds each one's content hash, and core's reader
# (`nix/nimble-deps.nix`) fails evaluation when the two disagree.
#
# The library is a deployment build, its flags stated here:
# - release, orc [IMPL]: the module is the kit and its own code, and orc is Nim's default.
#   Nim draft 226 (L13) is a refc fault, so I160's C scan is not run here;
# - not strict: no `-d:lcnKitStrictDestroy` (G438). `strictStubPackage`, the stub-wallet
#   library built strict, is a test build only: the contract suite runs against it once more
#   (G655, destroy with the registration queue's task alive);
# - `-d:noSignalHandler` and `--import:logos_sdk/base/hostsignals` (G340);
# - the kit's export list (Darwin) or version script (Linux), and its own `NimMain` prefix,
#   `liblogos_lez_rln_module`; on Linux `-z defs`, so a symbol nothing provides fails the
#   build rather than the Runtime's RTLD_NOW load;
# - the crate's static library, then `-lwallet_ffi` with an rpath to the `wallet_ffi` it was
#   linked with: ours (nix/lez.nix) for the package, the stub for the contract suites. Both
#   carry the install name `@rpath/libwallet_ffi.dylib` (on Linux, `libwallet_ffi.so`), so
#   the two libraries differ only in that rpath.
#
# The build checks, before it compiles, that generated/ is what this core's lcn-gen writes
# from the contract, and runs `lcn-gen lint-callbacks` over src/, generated/ and tools/
# (G464-G467); after it, that the output holds neither core's strict-destroy marker nor its
# test-hook marker (G438).
{
  pkgs,
  logosSdkCommon,
  logosSdk,
  # nix/crate.nix's static library and nix/lez.nix's `wallet_ffi`.
  crate,
  walletFfi,
  # logos_module/'s files the library needs; the second adds tests/.
  libSrc,
  testSrc,
  # The repository root, for the stub's name check (rust-lib/src/wallet.rs).
  root,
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
  ext = if isDarwin then "dylib" else "so";
  libName = "liblogos_lez_rln_module.${ext}";
  exportsFlag =
    if isDarwin then
      "--passL:-Wl,-exported_symbols_list,generated/lez_rln_module_kit.exports"
    else
      "--passL:-Wl,--version-script=generated/lez_rln_module_kit.map";
  # What the crate's static library needs from the system (S5's link, plan §7.2e).
  systemLibs =
    if isDarwin then
      "--passL:-lSystem --passL:-lc --passL:-lm --passL:-framework --passL:Security --passL:-framework --passL:CoreFoundation"
    else
      "--passL:-lgcc_s --passL:-lutil --passL:-lrt --passL:-lpthread --passL:-lm --passL:-ldl --passL:-lc";
  crateFlags =
    wallet:
    "--passL:${crate}/lib/libliblogos_lez_rln_module.a --passL:-L${wallet}/lib --passL:-lwallet_ffi"
    + " --passL:-Wl,-rpath,${wallet}/lib ${systemLibs}";
  definesLink = lib.optionalString hostPlatform.isLinux "--passL:-Wl,-z,defs";
  extraPaths = ''
    echo '--path:"${logosSdkCommon}"' >> nimble.paths
    echo '--path:"${logosSdk}"' >> nimble.paths
  '';

  # The crate's own test transport (wallet.rs, `wallet_ffi_test_transport`) in C, as its own
  # `libwallet_ffi` (stub/wallet_ffi_stub.c).
  stubWallet = pkgs.runCommandCC "lcn-lez-wallet-ffi-stub" { } (
    ''
      mkdir -p $out/lib
    ''
    + (
      if isDarwin then
        ''
          $CC -O1 -Wall -Werror -dynamiclib -install_name @rpath/libwallet_ffi.dylib \
            -o $out/lib/libwallet_ffi.dylib ${../stub/wallet_ffi_stub.c}
        ''
      else
        ''
          $CC -O1 -Wall -Werror -shared -fPIC -Wl,-soname,libwallet_ffi.so \
            -o $out/lib/libwallet_ffi.so ${../stub/wallet_ffi_stub.c}
        ''
    )
  );

  # The stub's twelve names are the crate's `extern "C"` block (stub/stub_names.py).
  stubNames = pkgs.runCommand "lez-rln-module-stub-names" { } ''
    ${pkgs.python3}/bin/python3 -I ${../stub/stub_names.py} \
      ${root + "/logos-lez-rln-module/rust-lib/src/wallet.rs"} ${../stub/wallet_ffi_stub.c}
    touch $out
  '';

  mkLibrary =
    {
      pname,
      wallet,
      description,
      strict ? false,
    }:
    nimDerivation {
      inherit pname;
      # [IMPL] lez_rln_module's own version (src/lez_rln_module.nim, `ModuleVersion`).
      version = "0.1.0";
      src = libSrc;
      buildPhase = ''
        runHook preBuild
        ${lcnGen} kit --confined --async-api \
          --configuration:lez_rln_module_configuration.cddl \
          --configuration-root:lez_rln.configuration --out:$TMPDIR/generated \
          lez_rln_module.cddl
        if ! diff -r $TMPDIR/generated generated; then
          echo "generated/ is not what this core's lcn-gen writes: regenerate it" >&2
          exit 1
        fi
        ${lcnGen} lint-callbacks --self-test
        ${lcnGen} lint-callbacks src generated tools
        ${extraPaths}
        mkdir -p build
        nim c --hints:off --mm:orc -d:release -d:noSignalHandler \
          ${lib.optionalString strict "-d:lcnKitStrictDestroy"} \
          --import:logos_sdk_common/base/hostsignals \
          ${exportsFlag} ${crateFlags wallet} ${definesLink} \
          --app:lib --nimMainPrefix:liblogos_lez_rln_module \
          --nimcache:$TMPDIR/nimcache-library -o:build/${libName} \
          src/lez_rln_module.nim
        nim c -r --hints:off --mm:orc -d:release \
          --nimcache:$TMPDIR/nimcache-declaration -o:$TMPDIR/declaration \
          tools/declaration.nim \
          lez_rln_module_configuration.cddl build/configuration-declaration.cbor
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
        install -Dm644 lez_rln_module.cddl $out/lez_rln_module.cddl
        install -Dm644 lez_rln_module_configuration.cddl $out/lez_rln_module_configuration.cddl
        # [DECISIONS G438] A deployment build: no strict-destroy kit, no test hooks. The
        # strict test build must hold the first, so a strict run cannot pass for the other.
        ${lib.optionalString strict ''
          if ! grep -qaF LCN_KIT_STRICT_DESTROY_BUILD $out/lib/${libName}; then
            echo "the strict build lacks LCN_KIT_STRICT_DESTROY_BUILD" >&2
            exit 1
          fi
        ''}
        for marker in ${
          lib.optionalString (!strict) "LCN_KIT_STRICT_DESTROY_BUILD"
        } LCN_TEST_HOOKS_BUILD; do
          if grep -rlaF "$marker" $out; then
            echo "the package holds $marker" >&2
            exit 1
          fi
        done
        runHook postInstall
      '';
      meta.description = description;
    };

  package = mkLibrary {
    pname = "lez-rln-module";
    wallet = walletFfi;
    description = "lez_rln_module: the LEZ RLN registry provider as a Logos Core module";
  };
  # The same library linked with the stub `wallet_ffi`: what the contract suites load.
  stubPackage = mkLibrary {
    pname = "lez-rln-module-stub-wallet";
    wallet = stubWallet;
    description = "lez_rln_module linked with the crate's no-wallet `wallet_ffi` stub, for its contract suites";
  };
  # The same, built with the strict-destroy kit (G438): a test build, never deployed.
  strictStubPackage = mkLibrary {
    pname = "lez-rln-module-stub-wallet-strict";
    wallet = stubWallet;
    strict = true;
    description = "lez_rln_module, stub wallet and the strict-destroy kit, for the contract suite";
  };

  # The suites (plan §8): every tests/test_*.nim under each memory manager, as the merge gate
  # asks (orc, refc, orc-release). The contract suites drive the library at
  # `LEZ_RLN_LIBRARY`, by path, the one parameter another build is named by; the
  # implementation suites link the module's procedures.
  # Loopback only: nothing reaches the LAN.
  testFiles = lib.filter (f: lib.hasPrefix "test_" f && lib.hasSuffix ".nim" f) (
    builtins.attrNames (builtins.readDir ../tests)
  );
  # A contract suite (test_contract_*) links nothing of the module: it loads the library by
  # path. An implementation suite (test_impl_*) links the crate with the stub wallet.
  linkFor =
    file:
    if lib.hasPrefix "test_impl_" file then
      crateFlags stubWallet
    else if lib.hasPrefix "test_contract_" file then
      ""
    else
      throw "tests/${file}: a suite is test_contract_* or test_impl_*";
  modes = {
    orc = "--mm:orc";
    refc = "--mm:refc";
    orc-release = "--mm:orc -d:release";
  };
  suite =
    {
      name,
      file,
      flags,
      library,
    }:
    nimDerivation {
      inherit name;
      src = testSrc;
      buildPhase = ''
        runHook preBuild
        ${extraPaths}
        export LEZ_RLN_LIBRARY=${library}/lib/${libName}
        export LEZ_RLN_CONTRACT=${library}/lez_rln_module.cddl
        export HOME=$TMPDIR
        nim c -r --hints:off ${flags} ${linkFor file} \
          --nimcache:$TMPDIR/nimcache --outdir:$TMPDIR/out tests/${file}
        runHook postBuild
      '';
    };
  checks = {
    lez-rln-module-stub-names = stubNames;
    # [G655] The contract suite once more, against the strict-destroy build.
    lez-rln-module-test_contract_lez_rln-strict = suite {
      name = "lez-rln-module-test_contract_lez_rln-strict";
      file = "test_contract_lez_rln.nim";
      flags = modes.orc;
      library = strictStubPackage;
    };
  }
  // lib.listToAttrs (
    lib.concatMap (
      file:
      lib.mapAttrsToList (
        mode: flags:
        let
          name = "lez-rln-module-${lib.removeSuffix ".nim" file}-${mode}";
        in
        lib.nameValuePair name (suite {
          inherit name file flags;
          library = stubPackage;
        })
      ) modes
    ) testFiles
  );

  # A `nimble.paths` for a checkout, `nix build …#dev-paths`, copied to logos_module/: the
  # locked packages and the SDK from the store, as the package uses them. No Nimble run.
  devPaths = pkgs.runCommand "lez-rln-module-nimble-paths" { } (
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
  inherit
    package
    stubPackage
    strictStubPackage
    stubWallet
    checks
    devPaths
    ;
}
