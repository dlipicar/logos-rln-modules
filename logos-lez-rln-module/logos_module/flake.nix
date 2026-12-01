# lez_rln_module's flake (native Rust SDK cdylib, stepSDK-plan §7.3 Offer 1):
# logos-lez-rln-module builds directly against `logos-sdk-rust` v0.1.0 (zero Nim runtime,
# zero Nim kit, zero C shim); LEZ v0.3.1's `wallet_ffi` and its local sequencer from
# nix/lez.nix; contract suite + lcn-conform + logos-module-check.
{
  description = "lez_rln_module: the LEZ RLN registry provider as a Logos Core module (Rust SDK)";

  inputs = {
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/f99f545d8ac485f69cb35db4285f9a51cb19c073";
    logos-sdk-nim = {
      url = "github:logos-co/logos-sdk-nim/bd6c67f7a2ca3abf1c07b9e3be0fbad65a466ed7";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    logos-sdk-rust = {
      url = "github:logos-co/logos-sdk-rust/09c315293aa2624ddb0eedbcdd898627f0aea271";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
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
