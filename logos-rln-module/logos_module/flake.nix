# rln_module's flake (native Rust SDK cdylib, stepSDK-plan §7.3 Offer 1):
# logos-rln-module builds directly against `logos-sdk-rust` v0.2.0 (zero Nim runtime, zero
# Nim kit, zero C shim), reaching `lez_rln_module` over `logos_sdk::consumer::RouteSet` +
# generated `lez_rln_module_client::Client`.
{
  description = "rln_module: RLN membership management as a Logos Core module (Rust SDK)";

  inputs = {
    logos-sdk-common.url = "github:logos-co/logos-sdk-common/cef76dbea36646ac9cb585e67a00b587f967b336";
    logos-sdk-nim = {
      url = "github:logos-co/logos-sdk-nim/9226c7aa24e296728bb3f3dcec15f20389a7c86e";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
    };
    # Core and the daemon only for the host-lost check's logosd (nix/module.nix): the same one
    # lcn-node runs, over this flake's common and sdk-nim.
    logos-core-nim = {
      url = "github:logos-co/logos-core-nim/f1f4a70028a7437799f957b1b5720422062f7bb6";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
    };
    logosd-nim = {
      url = "github:logos-co/logosd-nim/2857cba2e570580e6b38a216ec0b5c4e5448f9bf";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logos-core-nim.follows = "logos-core-nim";
    };
    logos-sdk-rust = {
      url = "github:logos-co/logos-sdk-rust/b9240f127b52fb447f060c2c27cae244dd7a0b73";
      inputs.logos-sdk-common.follows = "logos-sdk-common";
      inputs.logos-sdk-nim.follows = "logos-sdk-nim";
      inputs.logosd-nim.follows = "logosd-nim";
    };
    nixpkgs.follows = "logos-sdk-common/nixpkgs";
    lez.url = "github:logos-blockchain/logos-execution-zone/1a003bfbfb89fcf987f62975cd08a401169e1b8c";
    lez.inputs.rust-overlay.url = "github:oxalica/rust-overlay/3100cf6ff140fb298f09192de610f4037d3bab0f";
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
      # Phones (mobile plan M2.3): `test-android` on x86_64 Linux; `build-ios-rln-module` and
      # `test-ios` on a Mac with Xcode.
      apps = lib.genAttrs systems (system: (outputsFor system).apps);
    };
}
