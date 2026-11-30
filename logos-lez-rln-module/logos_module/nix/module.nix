# lez_rln_module's library (Rust SDK R7, stepSDK-plan §5, §6.5, §7.1 R7):
# Links the Rust staticlib (crate.nix) directly into `liblogos_lez_rln_module.{so,dylib}` with
# its rendered export list — zero Nim runtime, zero Nim kit.
# Keeps N-5d.4's existing `test_contract_lez_rln.nim` runnable UNCHANGED against the Rust-SDK
# shared library, plus `lcn-conform` and `logos-module-check`.
{
  pkgs,
  logosSdkCommon,
  logosSdk,
  logosSdkRust,
  crate,
  walletFfi,
  libSrc,
  testSrc,
  root,
}:
let
  lib = pkgs.lib;
  hostPlatform = pkgs.stdenv.hostPlatform;
  system = hostPlatform.system;
  isDarwin = hostPlatform.isDarwin;
  nim = pkgs.nim-2_2;
  lcnCommon = lib.getExe logosSdkCommon.packages.${system}.lcn-common;
  lcnConform = lib.getExe logosSdkCommon.packages.${system}.lcn-conform;
  logosSdkGen = lib.getExe' logosSdkRust.packages.${system}.logos-sdk-gen "logos-sdk-gen";
  logosModuleCheck = lib.getExe' logosSdkRust.packages.${system}.logos-module-check "logos-module-check";
  deps = import "${logosSdkCommon}/nix/nimble-deps.nix" {
    inherit (pkgs) lib fetchgit;
    lockFile = ../nimble.lock;
    hashesFile = ./nimble-deps.json;
  };
  nimDerivation = pkgs.callPackage "${logosSdkCommon}/nix/nim-derivation.nix" { inherit nim deps; };
  ext = if isDarwin then "dylib" else "so";
  libName = "liblogos_lez_rln_module.${ext}";
  exportsFile = if isDarwin then "rust/generated/lez_rln_module.exports" else "rust/generated/lez_rln_module.map";
  exportsFlag =
    if isDarwin then
      "-Wl,-exported_symbols_list,${exportsFile}"
    else
      "-Wl,--version-script=${exportsFile}";
  undefinedPrefix = if isDarwin then "-Wl,-u,_" else "-Wl,-u,";
  definesLink = lib.optionalString hostPlatform.isLinux "-Wl,-z,defs";
  extraPaths = ''
    echo '--path:"${logosSdkCommon}"' >> nimble.paths
    echo '--path:"${logosSdk}"' >> nimble.paths
  '';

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

  stubNames = pkgs.runCommand "lez-rln-module-stub-names" { } ''
    ${pkgs.python3}/bin/python3 -I ${../stub/stub_names.py} \
      ${root + "/logos-lez-rln-module/rust-lib/src/wallet.rs"} ${../stub/wallet_ffi_stub.c}
    touch $out
  '';

  # Generates configuration-declaration.cbor from the configuration CDDL (build-time data only).
  configDeclaration = nimDerivation {
    pname = "lez-rln-config-declaration";
    version = "0.1.0";
    src = libSrc;
    buildPhase = ''
      runHook preBuild
      ${extraPaths}
      mkdir -p build
      nim c -r --hints:off --mm:orc -d:release \
        --nimcache:$TMPDIR/nimcache-declaration -o:$TMPDIR/declaration \
        tools/declaration.nim \
        lez_rln_module_configuration.cddl build/configuration-declaration.cbor
      runHook postBuild
    '';
    installPhase = ''
      install -Dm644 build/configuration-declaration.cbor $out/configuration-declaration.cbor
    '';
  };

  mkLibrary =
    {
      pname,
      wallet,
      description,
    }:
    pkgs.stdenv.mkDerivation {
      inherit pname;
      version = "0.1.0";
      src = libSrc;
      nativeBuildInputs = lib.optional (!isDarwin) pkgs.binutils;
      buildPhase = ''
        runHook preBuild
        # Freshness check: committed rust/generated matches lcn-common describe + logos-sdk-gen.
        mkdir -p $TMPDIR/gen
        ${lcnCommon} describe \
          --configuration:lez_rln_module_configuration.cddl \
          --configuration-root:lez_rln.configuration \
          --out:$TMPDIR/gen \
          lez_rln_module.cddl
        ${logosSdkGen} render --async-api --sdk-path ::logos_rust_sdk::logos_sdk \
          --out $TMPDIR/gen $TMPDIR/gen/lez_rln_module.lcnbd
        for f in lez_rln_module_types.rs lez_rln_module_provider.rs lez_rln_module_client.rs \
                 lez_rln_module_module.rs lez_rln_module.map lez_rln_module.exports; do
          if ! diff -u "$TMPDIR/gen/$f" "rust/generated/$f"; then
            echo "rust/generated/$f is out of date: regenerate with logos-sdk-gen" >&2
            exit 1
          fi
        done

        mkdir -p build
        syms=$(sed -n 's/^    \(.*\);$/\1/p' rust/generated/lez_rln_module.map)
        us=""
        for x in $syms; do
          us="$us ${undefinedPrefix}$x"
        done
        native=$(cat ${crate}/lib/native-static-libs.txt)
        $CC -shared -o build/${libName} ${exportsFlag} ${definesLink} \
          $us ${crate}/lib/libliblogos_lez_rln_module.a \
          -L${wallet}/lib -lwallet_ffi -Wl,-rpath,${wallet}/lib \
          $native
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
        install -Dm644 ${configDeclaration}/configuration-declaration.cbor $out/configuration-declaration.cbor
        install -Dm644 lez_rln_module.cddl $out/lez_rln_module.cddl
        install -Dm644 lez_rln_module_configuration.cddl $out/lez_rln_module_configuration.cddl
        install -Dm644 rust/generated/lez_rln_module.lcnbd $out/lez_rln_module.lcnbd
        install -Dm644 rust/generated/lez_rln_module.map $out/lez_rln_module.map
        install -Dm644 rust/generated/lez_rln_module.exports $out/lez_rln_module.exports
        runHook postInstall
      '';
      meta.description = description;
    };

  package = mkLibrary {
    pname = "lez-rln-module";
    wallet = walletFfi;
    description = "lez_rln_module: the LEZ RLN registry provider as a Logos Core module (Rust SDK)";
  };
  stubPackage = mkLibrary {
    pname = "lez-rln-module-stub-wallet";
    wallet = stubWallet;
    description = "lez_rln_module (Rust SDK) linked with the stub wallet_ffi for contract suites";
  };

  # Unchanged N-5d.4 contract suite, driven against the Rust-SDK shared library.
  contractSuite = nimDerivation {
    name = "lez-rln-module-test_contract_lez_rln";
    src = testSrc;
    buildPhase = ''
      runHook preBuild
      ${extraPaths}
      export LEZ_RLN_LIBRARY=${stubPackage}/lib/${libName}
      export LEZ_RLN_CONTRACT=${stubPackage}/lez_rln_module.cddl
      export HOME=$TMPDIR
      nim c -r --hints:off --mm:orc \
        --nimcache:$TMPDIR/nimcache --outdir:$TMPDIR/out tests/test_contract_lez_rln.nim
      runHook postBuild
    '';
  };

  # lcn-conform check against the built Rust-SDK shared library (probe-free rows).
  # Note: the `init` row starts 4 concurrent instances in one process, whereas
  # lez_rln_module intentionally enforces one-instance-per-process (contract condition 4,
  # tested in test_contract_lez_rln.nim); we run `exports,call_surface,dispatch,diagnostics,async_provider`
  # with a valid configuration_input CBOR and 0700 state_dir.
  conformCheck = nimDerivation {
    name = "lez-rln-module-conform";
    src = libSrc;
    buildPhase = ''
      runHook preBuild
      ${extraPaths}
      mkdir -p build
      cat > build/mkcfg.nim <<'EOF'
      import std/[os, strutils]
      import results
      import logos_sdk_common/[cbor, commitment]
      import logos_sdk_common/iface/accept
      import logos_sdk_common/contracts/rc_types
      let doc = readFile(paramStr(1))
      let m = acceptContractSet(doc).get.primary.model
      let c = LogosNSModuleConfigurationSchemaCommitment(
        schema_root: @(schemaRoot(m)),
        schema_subtree_root: @(declarationRoot(m, m.find("lez_rln.configuration").get)),
      )
      let bytes = encode(LogosNSModuleConfigurationConfigurationInput(
        schema_commitment: c,
        value: encodeCbor(cborMap()),
        value_revision: 1,
      )).get
      for b in bytes:
        stdout.write(toHex(b, 2).toLowerAscii)
      EOF
      CFG_HEX=$(nim c -r --hints:off --mm:orc --nimcache:$TMPDIR/nimcache-cfg -o:$TMPDIR/mkcfg \
        build/mkcfg.nim ${stubPackage}/lez_rln_module_configuration.cddl)
      STATE_DIR=$TMPDIR/state
      mkdir -m 0700 "$STATE_DIR"
      ${lcnConform} check ${stubPackage}/lib/${libName} \
        --module:lez_rln_module \
        --desc:${stubPackage}/lez_rln_module.lcnbd \
        --config:"$CFG_HEX" \
        --state-dir:"$STATE_DIR" \
        --only:exports,call_surface,dispatch,diagnostics,async_provider 2>&1 | tee $TMPDIR/conform.log
      runHook postBuild
    '';
    installPhase = ''
      cp $TMPDIR/conform.log $out
    '';
  };

  # §4.4 binary hygiene check (process placement: upstream crate uses panic = "abort").
  glibcFloor = if hostPlatform.isLinux then pkgs.glibc.version else null;
  floorFlag = lib.optionalString (glibcFloor != null) "--glibc-floor ${glibcFloor}";
  moduleCheck = pkgs.runCommand "lez-rln-module-binary-check" {
    nativeBuildInputs = [ pkgs.python3 ] ++ lib.optional hostPlatform.isLinux pkgs.binutils;
  } ''
    set -euo pipefail
    ${logosModuleCheck} ${stubPackage}/lib/${libName} \
      --exports ${stubPackage}/lez_rln_module.${if isDarwin then "exports" else "map"} \
      --lang rust --placement process ${floorFlag} 2>&1 | tee $out
  '';

  checks = {
    lez-rln-module-stub-names = stubNames;
    lez-rln-module-test_contract_lez_rln = contractSuite;
    lez-rln-module-conform = conformCheck;
    lez-rln-module-binary-check = moduleCheck;
  };
in
{
  inherit
    package
    stubPackage
    stubWallet
    checks
    ;
}
