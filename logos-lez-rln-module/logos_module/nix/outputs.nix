# lez_rln_module's Nix outputs, per system. ../flake.nix only calls this file.
{
  system,
  lez,
  logosSdkCommon,
  logosSdk,
  pkgs,
  # The repository root: the crate (logos-lez-rln-module/rust-lib) and lcn-rust-shim.
  root,
}:
let
  lib = pkgs.lib;
  lezBuild = import ./lez.nix { inherit lez system; };
  crate = import ./crate.nix { inherit lezBuild root; };
  libFiles = [
    ../config.nims
    ../nimble.lock
    ../lez_rln_module.cddl
    ../lez_rln_module_configuration.cddl
    ../generated
    ../src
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
      crate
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
    lez-rln-crate = crate;
    wallet-ffi = lezBuild.walletFfi;
    lez-sequencer = lezBuild.sequencer;
    dev-paths = module.devPaths;
  };
  checks =
    module.checks
    // {
      # The crate's 64 tests run in its checkPhase.
      lez-rln-crate = crate;
    }
    // lib.optionalAttrs pkgs.stdenv.hostPlatform.isDarwin (
      import ./platform-checks.nix {
        inherit pkgs lezBuild;
        inherit (module) package;
      }
    );
  inherit lezBuild;
}
