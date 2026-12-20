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
  mkCrate,
  coreFfi,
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
  genDir = root + "/logos-lez-rln-module/rust-lib/src/generated";
  extraPaths = ''
    echo '--path:"${logosSdkCommon}"' >> nimble.paths
    echo '--path:"${logosSdk}"' >> nimble.paths
  '';

  stubCore = pkgs.runCommandCC "lcn-lez-core-ffi-stub" { } (
    ''
      mkdir -p $out/lib
    ''
    + (
      if isDarwin then
        ''
          $CC -O1 -Wall -Werror -dynamiclib -install_name @rpath/libcore_ffi.dylib \
            -o $out/lib/libcore_ffi.dylib ${../stub/wallet_ffi_stub.c}
        ''
      else
        ''
          $CC -O1 -Wall -Werror -shared -fPIC -Wl,-soname,libcore_ffi.so \
            -o $out/lib/libcore_ffi.so ${../stub/wallet_ffi_stub.c}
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

  realCrate = mkCrate {
    pname = "lcn-lez-rln-crate-real";
    coreFfi = coreFfi;
    doCheck = false;
  };
  stubCrate = mkCrate {
    pname = "lcn-lez-rln-crate";
    coreFfi = stubCore;
    doCheck = true;
  };

  mkLibrary =
    {
      pname,
      crate,
      description,
    }:
    pkgs.stdenv.mkDerivation {
      inherit pname;
      version = "0.1.0";
      src = libSrc;
      buildPhase = ''
        runHook preBuild
        # Freshness check: committed rust-lib/src/generated matches lcn-common describe + logos-sdk-gen.
        mkdir -p $TMPDIR/gen
        ${lcnCommon} describe \
          --configuration:lez_rln_module_configuration.cddl \
          --configuration-root:lez_rln.configuration \
          --out:$TMPDIR/gen \
          lez_rln_module.cddl
        ${logosSdkGen} render --async-api \
          --out $TMPDIR/gen $TMPDIR/gen/lez_rln_module.lcnbd
        for f in lez_rln_module_types.rs lez_rln_module_provider.rs lez_rln_module_client.rs \
                 lez_rln_module_module.rs lez_rln_module.map lez_rln_module.exports; do
          if ! diff -u "$TMPDIR/gen/$f" "${genDir}/$f"; then
            echo "rust-lib/src/generated/$f is out of date: regenerate with logos-sdk-gen" >&2
            exit 1
          fi
        done
        runHook postBuild
      '';
      installPhase = ''
        runHook preInstall
        install -Dm755 ${crate}/lib/${libName} $out/lib/${libName}
      ''
      + lib.optionalString isDarwin ''
        install_name_tool -id $out/lib/${libName} $out/lib/${libName}
      ''
      + ''
        install -Dm644 ${configDeclaration}/configuration-declaration.cbor $out/configuration-declaration.cbor
        install -Dm644 lez_rln_module.cddl $out/lez_rln_module.cddl
        install -Dm644 lez_rln_module_configuration.cddl $out/lez_rln_module_configuration.cddl
        install -Dm644 ${genDir}/lez_rln_module.lcnbd $out/lez_rln_module.lcnbd
        install -Dm644 ${genDir}/lez_rln_module.map $out/lez_rln_module.map
        install -Dm644 ${genDir}/lez_rln_module.exports $out/lez_rln_module.exports
        runHook postInstall
      '';
      meta.description = description;
    };

  package = mkLibrary {
    pname = "lez-rln-module";
    crate = realCrate;
    description = "lez_rln_module: the LEZ RLN registry provider as a native Logos Core Rust SDK cdylib";
  };
  stubPackage = mkLibrary {
    pname = "lez-rln-module-stub-wallet";
    crate = stubCrate;
    description = "lez_rln_module (native Rust SDK cdylib) linked with the stub core_ffi for contract suites";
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
      --lang rust --placement process \
      --allow-undef-prefix wallet_ffi_ --allow-undef-prefix primitives_ffi_ ${floorFlag} 2>&1 | tee $out
  '';

  # The Runtime's side of a panic: a real logosd, and the module's host ended with SIGABRT.
  # logosd is this flake's logosd-nim, which logos-sdk-rust's input follows: the daemon lcn-node
  # runs, over the same common, sdk-nim and core.
  logosd = logosSdkRust.inputs.logosd-nim.packages.${system};
  hostLost = pkgs.runCommand "lez-rln-module-host-lost" { nativeBuildInputs = [ pkgs.python3 ]; } ''
    set -euo pipefail
    python3 ${root + "/logos-rln-module/logos_module/tests/test_host_lost.py"} \
      --harness ${logosSdkRust}/tests/hosted \
      --logosd ${logosd.logosd} \
      --logosctl ${logosd.logosctl}/bin/logosctl \
      --desc-tools ${logosSdkRust.packages.${system}.desc-tools}/bin/desc_tools \
      --module lez_rln_module \
      --library ${stubPackage}/lib/${libName} \
      --package ${stubPackage} \
      --configuration '{}' \
      --method wallet_status 2>&1 | tee $out
  '';

  checks = {
    lez-rln-module-stub-names = stubNames;
    lez-rln-module-test_contract_lez_rln = contractSuite;
    lez-rln-module-conform = conformCheck;
    lez-rln-module-binary-check = moduleCheck;
  }
  // lib.optionalAttrs hostPlatform.isLinux { lez-rln-module-host-lost = hostLost; };
in
{
  inherit
    package
    stubPackage
    stubCrate
    stubCore
    checks
    ;
}
