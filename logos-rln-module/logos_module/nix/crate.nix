# logos-rln-module's crate (liblogos_rln_module 0.12.0, rust-lib/ unchanged) as a static
# library exporting `logos_rln_module_MODULE_*` and `logos_rln_module_CALL_*` directly
# through `logos-sdk-rust` (stepSDK-plan §5, §6.5, §7.1 R7; DECISIONS G605).
{
  lez,
  logosSdkRust,
  system,
  root,
}:
let
  inherit (lez.inputs) nixpkgs logos-nix rust-overlay;
  pkgs = import nixpkgs {
    inherit system;
    overlays = logos-nix.lib.nativeOverlays ++ [ rust-overlay.overlays.default ];
  };
  toolchain = pkgs.rust-bin.stable.latest.default;
  rustPlatform = pkgs.makeRustPlatform {
    cargo = toolchain;
    rustc = toolchain;
  };
  crateDir = "logos-rln-module/rust-lib";
  src = pkgs.runCommand "lcn-rln-crate-src" { } ''
    mkdir -p $out/logos-rln-module
    cp -r ${root + "/logos-rln-module/rust-lib"} $out/${crateDir}
    chmod -R u+w $out
    cp ${../rust/Cargo.lock} $out/${crateDir}/Cargo.lock
    mkdir -p $out/${crateDir}/generated
    cp ${../rust/provider_gen.rs} $out/${crateDir}/generated/provider_gen.rs
    cp ${../rust/generated/rln_module_types.rs} $out/${crateDir}/generated/rln_module_types.rs
    cp ${../rust/generated/rln_module_provider.rs} $out/${crateDir}/generated/rln_module_provider.rs
    cp ${../rust/generated/rln_module_module.rs} $out/${crateDir}/generated/rln_module_module.rs
    cp ${../rust/generated/lez_rln_module_types.rs} $out/${crateDir}/generated/lez_rln_module_types.rs
    cp ${../rust/generated/lez_rln_module_client.rs} $out/${crateDir}/generated/lez_rln_module_client.rs
    cp ${../rust/generated/lez_rln_module.cddl} $out/${crateDir}/generated/lez_rln_module.cddl
    cp -r ${root + "/lcn-rust-shim"} $out/logos-rln-module/logos-rust-sdk-src
    cp -r ${logosSdkRust} $out/logos-rln-module/logos-sdk-rust
    chmod -R u+w $out
  '';
in
rustPlatform.buildRustPackage {
  pname = "lcn-rln-crate";
  version = "0.12.0";
  inherit src;
  cargoRoot = crateDir;
  buildAndTestSubdir = crateDir;
  cargoLock.lockFile = ../rust/Cargo.lock;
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
    find . -path '*/release/libliblogos_rln_module.a' -exec cp {} $out/lib/ \;
    test -f $out/lib/libliblogos_rln_module.a
    cp native-static-libs.txt $out/lib/native-static-libs.txt
    runHook postInstall
  '';
}
