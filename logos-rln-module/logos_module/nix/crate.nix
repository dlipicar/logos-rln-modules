# logos-rln-module's crate (liblogos_rln_module 0.12.0, rust-lib/ as logos-rln-modules d9f8b3d5
# has it) as a static library over lcn-rust-shim (plan §3.2, DECISIONS G539), with its own
# tests (plan §8: 190, `lp_*` replaced by the crate's own test transport). S5's build, kept.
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
# lock's sha256; the lock has no git sources. Rust is the one lez_rln_module builds with
# (LEZ's pkgs at 1a003bfb, rust-overlay 3100cf6f: stable.latest, 1.99.0), so both crates
# share a toolchain; the module's metadata names 1.94.0 and its rust-version is 1.89. The
# build tools are upstream's (metadata.json `nix.rust.packages.build`).
#
# On macOS the crate's keychain backend runs the real `/usr/bin/security`. Its tests run here,
# inside a Nix build, as a `_nixbld` user with no login keychain (plan §8, the keychain
# guard): never as the owner's own `cargo test`.
{
  # LEZ v0.3.1, for its nixpkgs, logos-nix overlays and the module's rust-overlay.
  lez,
  system,
  # The repository root: rust-lib/ and lcn-rust-shim/ are read from it.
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
    mkdir -p $out/${crateDir}/generated
    cp ${../rust/provider_gen.rs} $out/${crateDir}/generated/provider_gen.rs
    cp -r ${root + "/lcn-rust-shim"} $out/logos-rln-module/logos-rust-sdk-src
  '';
in
rustPlatform.buildRustPackage {
  pname = "lcn-rln-crate";
  # The crate's own version (Cargo.toml).
  version = "0.12.0";
  inherit src;
  cargoRoot = crateDir;
  buildAndTestSubdir = crateDir;
  cargoLock.lockFile = root + "/${crateDir}/Cargo.lock";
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
  # The crate's tests, debug, as its CI runs them. The keystore tests write under HOME.
  checkType = "debug";
  doCheck = true;
  preCheck = ''
    export HOME=$(mktemp -d)
  '';
  installPhase = ''
    runHook preInstall
    mkdir -p $out/lib
    find . -path '*/release/libliblogos_rln_module.a' -exec cp {} $out/lib/ \;
    test -f $out/lib/libliblogos_rln_module.a
    runHook postInstall
  '';
}
