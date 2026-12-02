# lez_rln_module's Nix outputs, per system (Rust SDK R7).
{
  system,
  lez,
  logosSdkCommon,
  logosSdk,
  logosSdkRust,
  pkgs,
  root,
}:
let
  lib = pkgs.lib;
  lezBuild = import ./lez.nix { inherit lez system; };
  mkCrate = import ./crate.nix { inherit lezBuild logosSdkRust root; };
  libFiles = [
    ../config.nims
    ../nimble.lock
    ../lez_rln_module.cddl
    ../lez_rln_module_configuration.cddl
    ../generated
    ../tools
  ];
  libSrc = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions libFiles;
  };
  testSrc = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions (libFiles ++ [ ../tests ]);
  };
  module = import ./module.nix {
    inherit
      pkgs
      logosSdkCommon
      logosSdk
      logosSdkRust
      mkCrate
      libSrc
      testSrc
      root
      ;
    walletFfi = lezBuild.walletFfi;
  };
in
{
  packages = {
    lez-rln-module = module.package;
    default = module.package;
    lez-rln-module-stub-wallet = module.stubPackage;
    wallet-ffi-stub = module.stubWallet;
    lez-rln-crate = module.stubCrate;
    wallet-ffi = lezBuild.walletFfi;
    lez-sequencer = lezBuild.sequencer;
  };
  checks =
    module.checks
    // {
      lez-rln-crate = module.stubCrate;
    }
    // lib.optionalAttrs pkgs.stdenv.hostPlatform.isDarwin (
      import ./platform-checks.nix {
        inherit pkgs lezBuild;
        inherit (module) package;
      }
    );
  inherit lezBuild;
}
