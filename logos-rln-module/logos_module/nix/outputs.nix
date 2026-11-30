# rln_module's Nix outputs, per system. ../flake.nix only calls this file.
{
  system,
  lez,
  logosSdkCommon,
  logosSdk,
  pkgs,
  # The repository root: the crate (logos-rln-module/rust-lib), lcn-rust-shim, and
  # lez_rln_module's contract.
  root,
}:
let
  lib = pkgs.lib;
  crate = import ./crate.nix { inherit lez system root; };
  libFiles = [
    ../config.nims
    ../nimble.lock
    ../rln_module.cddl
    ../rln_module_configuration.cddl
    ../generated
    ../src
    ../tools
    (root + "/logos-lez-rln-module/logos_module/lez_rln_module.cddl")
  ];
  # Rooted at the repository, so src/module/lezroute.nim reads lez_rln_module's contract at
  # the path it has in a checkout (nix/module.nix, `sourceRoot`).
  libSrc = lib.fileset.toSource {
    inherit root;
    fileset = lib.fileset.unions libFiles;
  };
  testSrc = lib.fileset.toSource {
    inherit root;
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
      ;
  };
in
{
  packages = {
    rln-module = module.package;
    default = module.package;
    rln-crate = crate;
    dev-paths = module.devPaths;
  };
  checks = module.checks // {
    # The crate's 190 tests run in its checkPhase.
    rln-crate = crate;
  };
}
