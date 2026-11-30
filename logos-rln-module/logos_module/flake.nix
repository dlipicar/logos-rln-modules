# rln_module's flake: logos-rln-module's crate (unchanged) over lcn-rust-shim as a Logos Core
# module library, built against a logos-core-nim's SDK; the suites as checks. It reaches the
# chain through lez_rln_module (../../logos-lez-rln-module/logos_module) over a route, and
# links no `wallet_ffi`.
#
# A flake in logos-rln-module/logos_module/, so the module's own files, its flake.nix and
# rust-lib/ included, stay upstream's: nothing outside logos_module/ and ../../lcn-rust-shim
# differs from logos-rln-modules' d9f8b3d5.
#
#   nix build 'git+file://<logos-rln-modules checkout>?ref=logos-core-module&dir=logos-rln-module/logos_module' \
#     --override-input logos-core-nim 'git+file://<core checkout>?rev=f01756e9f5ed3d06d72095f1f86ef5713e7263dd'
#
# A flake that runs the module under logosd takes this one as an input, with
# `inputs.logos-core-nim.follows` naming its own logos-core-nim input, so the library is built
# with the SDK of the core that runs it (one SDK per build).
{
  description = "rln_module: RLN membership management as a Logos Core module";

  inputs = {
    # The language-neutral SDK base (Nim overlay, nixpkgs, nimble-deps helpers,
    # logos_sdk_common/testing/bypath) and the Nim module-kit SDK (logos_sdk, lcn-gen).
    logos-sdk-common.url = "github:dlipicar/logos-sdk-common/d8006f6d67f0e5746e92ab98dfc67342a82f51a7";
    logos-sdk-nim = {
      url = "github:dlipicar/logos-sdk-nim/4aa9e58a6373ea086e491ae4ef3cd916349f364c";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    nixpkgs.follows = "logos-sdk-common/nixpkgs";
    # Only for the crate's toolchain: LEZ v0.3.1's nixpkgs and logos-nix overlays with the
    # rust-overlay lez_rln_module's lock gives it (Rust 1.99.0), so both crates build with
    # one Rust. Nothing of LEZ is built here.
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
      # The systems logos-sdk-common builds for (G103 (b): Linux and macOS).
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
          # The repository root: the crate, lcn-rust-shim and lez_rln_module's contract.
          root = ../..;
        };
    in
    {
      packages = lib.genAttrs systems (system: (outputsFor system).packages);
      checks = lib.genAttrs systems (system: (outputsFor system).checks);
    };
}
