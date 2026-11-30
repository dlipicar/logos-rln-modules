# rln_module's library (Rust SDK R7, stepSDK-plan §5, §6.5, §7.1 R7):
# Links the Rust staticlib (crate.nix) directly into `liblogos_rln_module.{so,dylib}` with
# its rendered export list — zero Nim runtime, zero Nim kit.
# Keeps N-5d.4's existing `test_contract_rln.nim` runnable UNCHANGED against the Rust-SDK
# shared library, plus `lcn-conform` and `logos-module-check`.
{
  pkgs,
  logosSdkCommon,
  logosSdk,
  logosSdkRust,
  crate,
  libSrc,
  testSrc,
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
  sourceRoot = "source/logos-rln-module/logos_module";
  lezContract = "../../logos-lez-rln-module/logos_module/lez_rln_module.cddl";
  ext = if isDarwin then "dylib" else "so";
  libName = "liblogos_rln_module.${ext}";
  exportsFile = if isDarwin then "rust/generated/rln_module.exports" else "rust/generated/rln_module.map";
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

  configDeclaration = nimDerivation {
    pname = "rln-config-declaration";
    version = "0.1.0";
    src = libSrc;
    inherit sourceRoot;
    buildPhase = ''
      runHook preBuild
      ${extraPaths}
      mkdir -p build
      nim c -r --hints:off --mm:orc -d:release \
        --nimcache:$TMPDIR/nimcache-declaration -o:$TMPDIR/declaration \
        tools/declaration.nim \
        rln_module_configuration.cddl build/configuration-declaration.cbor
      runHook postBuild
    '';
    installPhase = ''
      install -Dm644 build/configuration-declaration.cbor $out/configuration-declaration.cbor
    '';
  };

  package = pkgs.stdenv.mkDerivation {
    pname = "rln-module";
    version = "0.1.0";
    src = libSrc;
    inherit sourceRoot;
    nativeBuildInputs = lib.optional (!isDarwin) pkgs.binutils;
    buildPhase = ''
      runHook preBuild
      # Freshness check: committed rust/generated matches lcn-common describe + logos-sdk-gen.
      mkdir -p $TMPDIR/gen
      ${lcnCommon} describe \
        --configuration:rln_module_configuration.cddl \
        --configuration-root:rln.configuration \
        --out:$TMPDIR/gen \
        rln_module.cddl
      ${logosSdkGen} render --async-api --sdk-path ::logos_rust_sdk::logos_sdk \
        --out $TMPDIR/gen $TMPDIR/gen/rln_module.lcnbd
      for f in rln_module_types.rs rln_module_provider.rs rln_module_client.rs \
               rln_module_module.rs rln_module.map rln_module.exports; do
        if ! diff -u "$TMPDIR/gen/$f" "rust/generated/$f"; then
          echo "rust/generated/$f is out of date: regenerate with logos-sdk-gen" >&2
          exit 1
        fi
      done
      if ! diff -u ${lezContract} rust/generated/lez_rln_module.cddl; then
        echo "rust/generated/lez_rln_module.cddl is out of date" >&2
        exit 1
      fi

      mkdir -p build
      syms=$(sed -n 's/^    \(.*\);$/\1/p' rust/generated/rln_module.map)
      us=""
      for x in $syms; do
        us="$us ${undefinedPrefix}$x"
      done
      native=$(cat ${crate}/lib/native-static-libs.txt)
      $CC -shared -o build/${libName} ${exportsFlag} ${definesLink} \
        $us ${crate}/lib/libliblogos_rln_module.a $native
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
      install -Dm644 rln_module.cddl $out/rln_module.cddl
      install -Dm644 rln_module_configuration.cddl $out/rln_module_configuration.cddl
      install -Dm644 rust/generated/rln_module.lcnbd $out/rln_module.lcnbd
      install -Dm644 rust/generated/rln_module.map $out/rln_module.map
      install -Dm644 rust/generated/rln_module.exports $out/rln_module.exports
      runHook postInstall
    '';
    meta.description = "rln_module: RLN membership management as a Logos Core module (Rust SDK)";
  };

  # Unchanged N-5d.4 contract suite, driven against the Rust-SDK shared library.
  contractSuite = nimDerivation {
    name = "rln-module-test_contract_rln";
    inherit sourceRoot;
    src = testSrc;
    buildPhase = ''
      runHook preBuild
      ${extraPaths}
      export RLN_LIBRARY=${package}/lib/${libName}
      export RLN_CONTRACT=${package}/rln_module.cddl
      export HOME=$TMPDIR
      nim c -r --hints:off --mm:orc \
        --nimcache:$TMPDIR/nimcache --outdir:$TMPDIR/out tests/test_contract_rln.nim
      runHook postBuild
    '';
  };

  # lcn-conform check against the built Rust-SDK shared library (probe-free rows).
  # Note: the `init` row starts 4 concurrent instances in one process, whereas
  # rln_module intentionally enforces one-instance-per-process (contract condition 4,
  # tested in test_contract_rln.nim); we run `exports,call_surface,dispatch,diagnostics,async_provider`
  # with a valid configuration_input CBOR and 0700 state_dir.
  conformCheck = nimDerivation {
    name = "rln-module-conform";
    inherit sourceRoot;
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
        schema_subtree_root: @(declarationRoot(m, m.find("rln.configuration").get)),
      )
      let val = encodeCbor(cborMap(
        (cbor("epoch_size_sec"), cbor(10'u64)),
        (cbor("provision"), cbor(false)),
      ))
      let bytes = encode(LogosNSModuleConfigurationConfigurationInput(
        schema_commitment: c,
        value: val,
        value_revision: 1,
      )).get
      for b in bytes:
        stdout.write(toHex(b, 2).toLowerAscii)
      EOF
      CFG_HEX=$(nim c -r --hints:off --mm:orc --nimcache:$TMPDIR/nimcache-cfg -o:$TMPDIR/mkcfg \
        build/mkcfg.nim ${package}/rln_module_configuration.cddl)
      STATE_DIR=$TMPDIR/state
      mkdir -m 0700 "$STATE_DIR"
      ${lcnConform} check ${package}/lib/${libName} \
        --module:rln_module \
        --desc:${package}/rln_module.lcnbd \
        --config:"$CFG_HEX" \
        --state-dir:"$STATE_DIR" \
        --only:exports,call_surface,dispatch,diagnostics,async_provider 2>&1 | tee $TMPDIR/conform.log
      runHook postBuild
    '';
    installPhase = ''
      cp $TMPDIR/conform.log $out
    '';
  };

  glibcFloor = if hostPlatform.isLinux then pkgs.glibc.version else null;
  floorFlag = lib.optionalString (glibcFloor != null) "--glibc-floor ${glibcFloor}";
  moduleCheck = pkgs.runCommand "rln-module-binary-check" {
    nativeBuildInputs = [ pkgs.python3 ] ++ lib.optional hostPlatform.isLinux pkgs.binutils;
  } ''
    set -euo pipefail
    ${logosModuleCheck} ${package}/lib/${libName} \
      --exports ${package}/rln_module.${if isDarwin then "exports" else "map"} \
      --lang rust --placement process ${floorFlag} 2>&1 | tee $out
  '';

  checks = {
    rln-module-test_contract_rln = contractSuite;
    rln-module-conform = conformCheck;
    rln-module-binary-check = moduleCheck;
  };
in
{
  inherit package checks;
}
