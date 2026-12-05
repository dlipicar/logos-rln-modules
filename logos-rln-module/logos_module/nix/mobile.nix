# rln_module on phones (mobile plan M2.3): the same crate, built by logos-sdk-rust's
# `mkLogosRustModule` for Android (x86_64 and arm64, API 33, on x86_64 Linux) and iOS (arm64 devices
# and the arm64 simulator, iOS 15.0, with the Mac's Xcode), under the crate's `mobile` profile: a
# phone's process is the app's, so a panic unwinds and fails this instance alone (DECISIONS G784's own
# condition). The desktop build (crate.nix, module.nix) keeps `release`, which aborts (G784, G786).
#
# Each library passes logos-sdk-common's `mobile-audit` (G910) and rustc's own `panic` under the
# profile is read (`panic.txt`). The crate's tests are built for each target too: `test-android` runs
# the x86_64 ones on an emulator (logos-sdk-common's runner), `test-ios` the simulator's on a simulator
# it creates and deletes. These are outputs of their own: the desktop's packages and checks do not
# change.
{
  system,
  pkgs,
  logosSdkCommon,
  logosSdkRust,
  root,
}:
let
  lib = pkgs.lib;
  generated = root + "/logos-rln-module/rust-lib/src/generated";
  # The crate as crate.nix lays it out: its path dependency on the SDK crate resolves.
  src = pkgs.runCommand "lcn-rln-mobile-src" { } ''
    mkdir -p $out/logos-rln-module
    cp -r ${root + "/logos-rln-module/rust-lib"} $out/logos-rln-module/rust-lib
    cp -r ${logosSdkRust} $out/logos-rln-module/logos-sdk-rust
    chmod -R u+w $out
  '';
  androidTargets = {
    x86_64-linux-android = "x86_64";
    aarch64-linux-android = "arm64";
  };
  iosTargets = [
    "aarch64-apple-ios"
    "aarch64-apple-ios-sim"
  ];
  module =
    target:
    logosSdkRust.lib.mkLogosRustModule {
      inherit system src target;
      pname = "rln-module";
      version = "0.12.0";
      moduleName = "rln_module";
      libName = "logos_rln_module";
      exportsFile = generated + (if androidTargets ? ${target} then "/rln_module.map" else "/rln_module.exports");
      asyncApiSymbol = "logos_rln_module_MODULE_async_api";
      cargoLock.lockFile = root + "/logos-rln-module/rust-lib/Cargo.lock";
      cargoExtraArgs = "--manifest-path logos-rln-module/rust-lib/Cargo.toml";
      profile = "mobile";
      tests = true;
    };
  rustTests = "python3 -I ${./rust_mobile_tests.py}";
  list = ./mobile.list;
  # The tests of a target, named `<test>-mobile` as the list's runner expects, in `bin/`.
  testsBin =
    target:
    pkgs.runCommand "rln-module-${target}-tests-bin" { } ''
      mkdir -p $out/bin
      for t in ${(module target).tests}/bin/*; do
        cp "$t" "$out/bin/$(basename "$t")-mobile"
      done
    '';

  android = lib.optionalAttrs (system == "x86_64-linux") (
    let
      byAbi = lib.mapAttrs' (t: abi: lib.nameValuePair abi t) androidTargets;
      sdk = logosSdkCommon.packages.${system}.android-sdk;
      # What the runner pushes beside the tests: a directory to start them in. They read nothing; they
      # write under TMPDIR, which the runner empties before each.
      data = pkgs.runCommand "rln-module-android-data" { } ''
        mkdir -p $out/repo
        echo "rln_module's crate tests start here (mobile plan M2.3)" >$out/repo/README
      '';
      testAndroid = pkgs.writeShellApplication {
        name = "test-android";
        runtimeInputs = [
          pkgs.coreutils
          pkgs.gnugrep
          pkgs.python3
        ];
        text = ''
          # Built alongside, so a run also proves the arm64 tests and libraries build and pass their
          # audit: ${(module "aarch64-linux-android").tests} ${module "aarch64-linux-android"}
          # and the x86_64 library: ${module "x86_64-linux-android"}
          sdk=${sdk}
          suites=${testsBin "x86_64-linux-android"}/bin
          data=${data}
          roots="TMPDIR tmp"
          mobile=(${rustTests})
          list=${list}
          variants=(mobile)
          systemImage="system-images;android-35;default;x86_64"
          ${builtins.readFile "${logosSdkCommon}/nix/test-android.sh"}
        '';
      };
    in
    {
      packages = lib.listToAttrs (
        lib.concatMap (abi: [
          (lib.nameValuePair "rln-module-android-${abi}" (module byAbi.${abi}))
          (lib.nameValuePair "rln-module-android-${abi}-tests" (module byAbi.${abi}).tests)
        ]) (lib.attrValues androidTargets)
      );
      apps.test-android = {
        type = "app";
        program = lib.getExe testAndroid;
      };
    }
  );

  ios = lib.optionalAttrs (system == "aarch64-darwin") (
    let
      buildIos = pkgs.writeShellApplication {
        name = "build-ios-rln-module";
        text = ''
          # Usage: build-ios-rln-module [DIR]   writes DIR/<target>/liblogos_rln_module.dylib with its
          # build.log, panic.txt and audit.txt, for each iOS target (default build/ios).
          out=''${1:-build/ios}
        ''
        + lib.concatMapStrings (t: ''
          echo "== ${t}"
          ${lib.getExe (module t)} "$out/${t}"
        '') iosTargets;
      };
      testIos = pkgs.writeShellApplication {
        name = "test-ios";
        runtimeInputs = [
          pkgs.coreutils
          pkgs.jq
          pkgs.python3
        ];
        text = ''
          buildSim=${lib.getExe (module "aarch64-apple-ios-sim").tests}
          buildDevice=${lib.getExe (module "aarch64-apple-ios").tests}
          mobile=(${rustTests})
          list=${list}
          ${builtins.readFile ./test-ios.sh}
        '';
      };
    in
    {
      apps = {
        build-ios-rln-module = {
          type = "app";
          program = lib.getExe buildIos;
        };
        test-ios = {
          type = "app";
          program = lib.getExe testIos;
        };
      };
    }
  );
in
{
  packages = android.packages or { };
  apps = (android.apps or { }) // (ios.apps or { });
}
