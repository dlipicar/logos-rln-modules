# lez_rln_module's flake (Rust SDK R7 acceptance port, stepSDK-plan §5, §6.5, §7.1 R7):
# logos-lez-rln-module's crate (unchanged) over the stand-in `logos-rust-sdk` + `logos-sdk-rust`
# as a Logos Core module library (zero Nim runtime, zero Nim kit); LEZ v0.3.1's `wallet_ffi`
# and its local sequencer from nix/lez.nix; contract suite + lcn-conform + logos-module-check.
{
  description = "lez_rln_module: the LEZ RLN registry provider as a Logos Core module (Rust SDK)";

  inputs = {
    logos-sdk-common.url = "github:dlipicar/logos-sdk-common/eb32c53dffb48226453629ddfbc28c9abf655368";
    logos-sdk-nim = {
      url = "github:dlipicar/logos-sdk-nim/4aa9e58a6373ea086e491ae4ef3cd916349f364c";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    logos-sdk-rust = {
      url = "github:dlipicar/logos-sdk-rust";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    nixpkgs.follows = "logos-sdk-common/nixpkgs";
    # LEZ v0.3.1 by commit, with the rust-overlay logos-lez-rln-module's lock gives it (Rust 1.99.0).
    lez.url = "github:logos-blockchain/logos-execution-zone/1a003bfbfb89fcf987f62975cd08a401169e1b8c";
    lez.inputs.rust-overlay.url = "github:oxalica/rust-overlay/3100cf6ff140fb298f09192de610f4037d3bab0f";
  };

  outputs =
    {
      self,
      nixpkgs,
      logos-sdk-common,
      logos-sdk-nim,
      logos-sdk-rust,
      lez,
    }:
    let
      lib = nixpkgs.lib;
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
          logosSdkRust = logos-sdk-rust;
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ (import "${logos-sdk-common}/nix/nim-overlay.nix") ];
          };
          root = ../..;
        };
    in
    {
      packages = lib.genAttrs systems (system: (outputsFor system).packages);
      checks = lib.genAttrs systems (system: (outputsFor system).checks);
      lezBuild = lib.genAttrs systems (system: (outputsFor system).lezBuild);
    };
}
