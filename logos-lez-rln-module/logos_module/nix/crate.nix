# logos-lez-rln-module's crate (liblogos_lez_rln_module 5.1.0, rust-lib/ as logos-rln-modules
# d9f8b3d5 has it) as a static library over lcn-rust-shim (plan §3.2, DECISIONS G539), with
# its own tests (plan §8: 64, `wallet_ffi` stubbed by the crate's test transport).
#
# The source is laid out as the module builder lays it out, so neither Cargo.toml nor
# Cargo.lock changes:
# - rust-lib/ as it is;
# - rust-lib/generated/provider_gen.rs: our scaffold (../rust/provider_gen.rs), the
#   generator's names and dispatch over lcn-rust-shim, and the C entry points the Nim module
#   calls (G539) — the file upstream's `nix run .#generate` writes there (gitignored);
# - logos-rust-sdk-src/: lcn-rust-shim, the path Cargo.toml names for `logos-rust-sdk`.
#
# The build runs with --locked: each crate is a fixed-output download checked against the
# lock's sha256, and `rln-layouts` (logos-lez-rln b51af739, the downloads record's R-6) by
# its content hash below. Rust is LEZ's (stable.latest at rust-overlay 3100cf6f, 1.99.0),
# one toolchain for the crate, `wallet_ffi` and the sequencer; the module's metadata names
# 1.94.0 and its rust-version is 1.87. The environment is upstream's (metadata.json
# `nix.rust`): its build tools and `RISC0_SKIP_BUILD_KERNELS=1`. The crate has no risc0-sys,
# so the switch skips nothing here; risc0-circuit-recursion 4.0.4 is LEZ's, so LEZ's
# fixed-output archive serves its build script (L16).
{
  # nix/lez.nix's result: LEZ's pkgs, the toolchain and the recursion archive.
  lezBuild,
  # The repository root: rust-lib/ and lcn-rust-shim/ are read from it.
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
    mkdir -p $out/${crateDir}/generated
    cp ${../rust/provider_gen.rs} $out/${crateDir}/generated/provider_gen.rs
    cp -r ${root + "/lcn-rust-shim"} $out/logos-lez-rln-module/logos-rust-sdk-src
  '';
in
rustPlatform.buildRustPackage {
  pname = "lcn-lez-rln-crate";
  # The crate's own version (Cargo.toml).
  version = "5.1.0";
  inherit src;
  cargoRoot = crateDir;
  buildAndTestSubdir = crateDir;
  cargoLock = {
    lockFile = root + "/${crateDir}/Cargo.lock";
    outputHashes = {
      "rln-layouts-0.1.0" = "sha256-QFcM8zp0rUZtMlQJUObPNXhKn2Jp/deo516ihwxtD/g=";
    };
  };
  cargoBuildFlags = [ "--lib" ];
  # upstream's metadata.json `nix.rust.packages.build`
  nativeBuildInputs = with pkgs; [
    pkg-config
    perl
    protobuf
    cmake
    python3
    clang
  ];
  # The builder runs cargo itself; cmake is only a tool here.
  dontUseCmakeConfigure = true;
  RISC0_SKIP_BUILD_KERNELS = "1";
  RECURSION_SRC_PATH = "${lezBuild.recursionZkr}";
  # The crate's tests, debug, as its CI runs them.
  checkType = "debug";
  doCheck = true;
  preCheck = ''
    export HOME=$(mktemp -d)
  '';
  installPhase = ''
    runHook preInstall
    mkdir -p $out/lib
    find . -path '*/release/libliblogos_lez_rln_module.a' -exec cp {} $out/lib/ \;
    test -f $out/lib/libliblogos_lez_rln_module.a
    runHook postInstall
  '';
}
