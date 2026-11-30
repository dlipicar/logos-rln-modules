# lez_rln_module's flake: logos-lez-rln-module's crate (unchanged) over lcn-rust-shim as a
# Logos Core module library, built against a logos-core-nim's SDK; LEZ v0.3.1's `wallet_ffi`
# and its local sequencer from our copy of LEZ's recipe (nix/lez.nix); the suites as checks.
#
# A flake in logos-lez-rln-module/logos_module/, so the module's own files, its flake.nix and
# rust-lib/ included, stay upstream's: nothing outside logos_module/ and ../../lcn-rust-shim
# differs from logos-rln-modules' d9f8b3d5.
#
#   nix build 'git+file://<logos-rln-modules checkout>?ref=logos-core-module&dir=logos-lez-rln-module/logos_module' \
#     --override-input logos-core-nim 'git+file://<core checkout>?rev=f01756e9f5ed3d06d72095f1f86ef5713e7263dd'
#
# A flake that runs the module under logosd takes this one as an input, with
# `inputs.logos-core-nim.follows` naming its own logos-core-nim input, so the library is built
# with the SDK of the core that runs it (one SDK per build).
{
  description = "lez_rln_module: the LEZ RLN registry provider as a Logos Core module";

  inputs = {
    # The language-neutral SDK base (Nim overlay, nixpkgs, nimble-deps helpers,
    # logos_sdk_common/testing/bypath) and the Nim module-kit SDK (logos_sdk, lcn-gen).
    logos-sdk-common.url = "github:dlipicar/logos-sdk-common/d8006f6d67f0e5746e92ab98dfc67342a82f51a7";
    logos-sdk-nim = {
      url = "github:dlipicar/logos-sdk-nim/4aa9e58a6373ea086e491ae4ef3cd916349f364c";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    nixpkgs.follows = "logos-sdk-common/nixpkgs";
    # LEZ v0.3.1 by commit, with the rust-overlay logos-lez-rln-module's lock gives it
    # (flake.lock at d9f8b3d5: Rust 1.99.0). LEZ's other inputs are LEZ's own lock's.
    lez.url = "github:logos-blockchain/logos-execution-zone/1a003bfbfb89fcf987f62975cd08a401169e1b8c";
    lez.inputs.rust-overlay.url = "github:oxalica/rust-overlay/3100cf6ff140fb298f09192de610f4037d3bab0f";
  };

  outputs =
    {
      self,
      nixpkgs,
      logos-sdk-common,
      logos-sdk-nim,
      lez,
    }:
    let
      lib = nixpkgs.lib;
      # The systems logos-sdk-common and LEZ both build for (G103 (b): Linux and macOS).
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      outputsFor =
        system:
        import ./nix/outputs.nix {
          inherit system lez;
          logosSdkCommon = logos-sdk-common;
          logosSdk = logos-sdk-nim;
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ (import "${logos-sdk-common}/nix/nim-overlay.nix") ];
          };
          # The repository root: the crate and lcn-rust-shim (nix/crate.nix).
          root = ../..;
        };
    in
    {
      packages = lib.genAttrs systems (system: (outputsFor system).packages);
      checks = lib.genAttrs systems (system: (outputsFor system).checks);
      # nix/lez.nix's attributes, for §3.12's four checks (tools/platform-checks.sh).
      lezBuild = lib.genAttrs systems (system: (outputsFor system).lezBuild);
    };
}
