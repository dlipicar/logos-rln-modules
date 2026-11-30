# logos-lez-rln-module's crate (liblogos_lez_rln_module 5.1.0, rust-lib/ unchanged) as a static
# library exporting `logos_lez_rln_module_MODULE_*` and `logos_lez_rln_module_CALL_*` directly
# through `logos-sdk-rust` (stepSDK-plan §5, §6.5, §7.1 R7; DECISIONS G605).
{
  lezBuild,
  logosSdkRust,
  root,
}:
let
  pkgs = lezBuild.pkgs;
  toolchain = lezBuild.rustToolchain;
  rustPlatform = pkgs.makeRustPlatform {
    cargo = toolchain;
    rustc = toolchain;
  };
  crateDir = "logos-lez-rln-module/rust-lib";
  src = pkgs.runCommand "lcn-lez-rln-crate-src" { } ''
    mkdir -p $out/logos-lez-rln-module
    cp -r ${root + "/logos-lez-rln-module/rust-lib"} $out/${crateDir}
    chmod -R u+w $out
    cp ${../rust/Cargo.lock} $out/${crateDir}/Cargo.lock
    mkdir -p $out/${crateDir}/generated
    cp ${../rust/provider_gen.rs} $out/${crateDir}/generated/provider_gen.rs
    cp ${../rust/generated/lez_rln_module_types.rs} $out/${crateDir}/generated/lez_rln_module_types.rs
    cp ${../rust/generated/lez_rln_module_provider.rs} $out/${crateDir}/generated/lez_rln_module_provider.rs
    cp ${../rust/generated/lez_rln_module_module.rs} $out/${crateDir}/generated/lez_rln_module_module.rs
    cp -r ${root + "/lcn-rust-shim"} $out/logos-lez-rln-module/logos-rust-sdk-src
    cp -r ${logosSdkRust} $out/logos-lez-rln-module/logos-sdk-rust
    chmod -R u+w $out
  '';
in
rustPlatform.buildRustPackage {
  pname = "lcn-lez-rln-crate";
  version = "5.1.0";
  inherit src;
  cargoRoot = crateDir;
  buildAndTestSubdir = crateDir;
  cargoLock = {
    lockFile = ../rust/Cargo.lock;
    outputHashes = {
      "rln-layouts-0.1.0" = "sha256-QFcM8zp0rUZtMlQJUObPNXhKn2Jp/deo516ihwxtD/g=";
    };
  };
  cargoBuildFlags = [ "--lib" ];
  nativeBuildInputs = with pkgs; [
    pkg-config
    perl
    protobuf
    cmake
    python3
    clang
  ];
  dontUseCmakeConfigure = true;
  RISC0_SKIP_BUILD_KERNELS = "1";
  RECURSION_SRC_PATH = "${lezBuild.recursionZkr}";
  checkType = "debug";
  doCheck = true;
  preCheck = ''
    export HOME=$(mktemp -d)
  '';
  postBuild = ''
    cargo rustc --manifest-path ${crateDir}/Cargo.toml --lib --release --offline --locked \
      -- --print native-static-libs 2>&1 \
      | sed -n 's/.*native-static-libs: //p' | tail -1 > native-static-libs.txt
  '';
  installPhase = ''
    runHook preInstall
    mkdir -p $out/lib
    find . -path '*/release/libliblogos_lez_rln_module.a' -exec cp {} $out/lib/ \;
    test -f $out/lib/libliblogos_lez_rln_module.a
    cp native-static-libs.txt $out/lib/native-static-libs.txt
    runHook postInstall
  '';
}
