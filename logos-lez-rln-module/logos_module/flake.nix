# lez_rln_module's flake (native Rust SDK cdylib, stepSDK-plan §7.3 Offer 1):
# logos-lez-rln-module builds directly against `logos-sdk-rust` v0.2.0 (zero Nim runtime,
# zero Nim kit, zero C shim); LEZ v0.4.1's `core_ffi` and its local sequencer from
# nix/lez.nix; contract suite + lcn-conform + logos-module-check.
{
  description = "lez_rln_module: the LEZ RLN registry provider as a Logos Core module (Rust SDK)";

  inputs = {
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/c38d1503e55884950caa6f3179025ba713ceba78";
    logos-sdk-nim = {
      url = "github:logos-co/logos-sdk-nim/94f9b51d386a643eddf3bb21e02c68749eff07f4";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    # Core and the daemon only for the host-lost check's logosd (nix/module.nix): the same one
    # lcn-node runs, over this flake's common and sdk-nim.
    logos-core-nim = {
      url = "github:logos-co/logos-core-nim/2a7994a6f2f0731891ff75cbc48d6e01d647edf9";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
    logosd-nim = {
      url = "github:logos-co/logosd-nim/81364561e3e7f023eb200518719ea834b370c185";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logos-core-nim.follows = "logos-core-nim";
    };
    logos-sdk-rust = {
      url = "github:logos-co/logos-sdk-rust/95a4dfdb97e6a759b0fbe6dc437478e25f92b935";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logosd-nim.follows = "logosd-nim";
    };
    nixpkgs.follows = "logos-sdk-common/nixpkgs";
    # LEZ v0.4.1 by commit (uses LEZ's own rust-overlay and rust-toolchain.toml).
    lez.url = "github:logos-blockchain/logos-execution-zone/347821138182b9daf09b5a8472ef003d959f51b2";
  };

  outputs =
    {
      self,
      nixpkgs,
      logos-sdk-common,
      logos-sdk-nim,
      logos-core-nim,
      logosd-nim,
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
