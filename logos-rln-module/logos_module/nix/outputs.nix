# rln_module's Nix outputs, per system (Rust SDK R7).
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
  crate = import ./crate.nix { inherit lez logosSdkRust system root; };
  libFiles = [
    ../config.nims
    ../nimble.lock
    ../rln_module.cddl
    ../rln_module_configuration.cddl
    ../generated
    ../tools
    (root + "/logos-lez-rln-module/logos_module/lez_rln_module.cddl")
    (root + "/logos-rln-module/rust-lib/src/generated")
  ];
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
      logosSdkRust
      crate
      libSrc
      testSrc
      root
      ;
  };
  # Phones (mobile plan M2.3): packages and apps of their own; the desktop's are as before.
  mobile = import ./mobile.nix {
    inherit
      system
      pkgs
      logosSdkCommon
      logosSdkRust
      root
      ;
  };
in
{
  packages = {
    rln-module = module.package;
    default = module.package;
    rln-crate = crate;
  }
  // mobile.packages;
  checks = module.checks // {
    rln-crate = crate;
  };
  inherit (mobile) apps;
}
