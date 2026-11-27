# LEZ v0.3.1's `wallet_ffi` and its standalone sequencer, built with our own copy of LEZ's
# recipe (plan §3.12, DECISIONS G546, G549). LEZ is taken by commit (`1a003bfb`, which tag
# v0.3.1 names) with the inputs logos-lez-rln-module's lock gives it: LEZ's own lock, except
# rust-overlay, which the module overrides (`3100cf6f`, Rust 1.99.0). Nothing in LEZ is
# patched: the build arguments below repeat LEZ's flake.nix `commonArgs` (l.60-183 at
# 1a003bfb) and its `walletFfiPackage` (l.184-198), with three changes, all for macOS:
#
# 1. [G549] The Metal Toolchain is pinned. `metalToolchain` is a derivation attribute, so it is
#    hashed into every derivation made from `commonArgs`, and our `xcrun` (itself a hashed
#    input) runs `metal`/`metallib` only from the cryptex mount whose `ToolchainInfo.plist`
#    names that identifier, and fails, naming the pin and what it found, when none does. LEZ's
#    wrapper takes the first mount its glob matches (flake.nix:134) and falls back to the
#    system's own lookup; ours does neither.
# 2. [G549] `/usr/bin` is not appended to the build's path (LEZ flake.nix:180). Our `xcrun`
#    calls `/usr/bin/xcrun` by its full path, as LEZ's does (l.138, l.151), for the SDK path
#    and for every call that is not `metal`/`metallib`; that is the one system tool.
# 3. [IMPL] Each binary gets a dependency build of its own, with its own final cargo arguments
#    (plan §7.2f, S6): on macOS cargo does not re-root a build script's recorded paths when a
#    crate recompiles in the final build, and each derivation builds in its own directory.
#
# The darwin sandbox is off on every macOS builder (`sandbox = false`, the macOS default; LEZ
# flake.nix:176): the build reads the Metal Toolchain from the system (the owner's exception,
# G549). No nix.conf is changed.
{ lez, system }:
let
  inherit (lez.inputs)
    nixpkgs
    logos-nix
    rust-overlay
    crane
    logos-blockchain-circuits
    rust-rapidsnark
    ;
  pkgs = import nixpkgs {
    inherit system;
    overlays = logos-nix.lib.nativeOverlays ++ [ rust-overlay.overlays.default ];
  };
  lib = pkgs.lib;
  isDarwin = pkgs.stdenv.isDarwin;
  rustToolchain = pkgs.rust-bin.stable.latest.default;
  craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;
  src = lez.outPath;
  cargoLock = builtins.fromTOML (builtins.readFile "${lez}/Cargo.lock");

  # LEZ flake.nix:67-100, unchanged: the risc0 recursion archive, found from the lock. Its
  # origin answers 403; the Logos cache holds the fixed-output path (L16).
  risc0CircuitRecursion = builtins.head (
    builtins.filter (p: p.name == "risc0-circuit-recursion") cargoLock.package
  );
  risc0CircuitRecursionCrate = pkgs.fetchurl {
    url = "https://static.crates.io/crates/risc0-circuit-recursion/${risc0CircuitRecursion.version}/download";
    sha256 = risc0CircuitRecursion.checksum;
    name = "risc0-circuit-recursion-${risc0CircuitRecursion.version}.crate";
  };
  recursionZkrHash =
    let
      hashFile =
        pkgs.runCommand "extract-risc0-recursion-zkr-hash" { nativeBuildInputs = [ pkgs.gnutar ]; }
          ''
            tmp=$(mktemp -d)
            tar xf ${risc0CircuitRecursionCrate} -C "$tmp"
            hash=$(grep -o '"[0-9a-f]\{64\}"' \
              "$tmp/risc0-circuit-recursion-${risc0CircuitRecursion.version}/build.rs" \
              | head -1 | tr -d '"')
            printf '%s' "$hash" > $out
          '';
    in
    builtins.replaceStrings [ "\n" " " ] [ "" "" ] (builtins.readFile hashFile);
  recursionZkr = pkgs.fetchurl {
    url = "https://risc0-artifacts.s3.us-west-2.amazonaws.com/zkr/${recursionZkrHash}.zip";
    sha256 = recursionZkrHash;
  };

  # [G549] The pinned Metal Toolchain: the `Identifier` of its `ToolchainInfo.plist`. On the
  # Mac it is the component's build 27B47 (`metal --version`: metalfe-32023.922.4), which
  # Xcode 27.2 (27B52) installs. A move is a planned change, cleared by planning (§3.12
  # rule 3); it changes every store path below.
  metalToolchain = "com.apple.dt.toolchain.Metal.32023.922.4";

  # [G549] `xcrun` for risc0-sys's Metal kernels. Arguments are parsed as LEZ's wrapper parses
  # them (flake.nix:114-151); the mount is chosen by the pin, never by glob order.
  xcrun = pkgs.writeShellScriptBin "xcrun" ''
    pin=${lib.escapeShellArg metalToolchain}
    orig=("$@")

    sdk=
    tool=
    args=()
    while [ $# -gt 0 ]; do
      case "$1" in
        --sdk) sdk=$2; shift 2 ;;
        metal|metallib)
          if [ -z "$tool" ]; then tool=$1; else args+=("$1"); fi
          shift
          ;;
        *) args+=("$1"); shift ;;
      esac
    done

    if [ -z "$tool" ]; then
      exec /usr/bin/xcrun "''${orig[@]}"
    fi

    chosen=
    found=
    for tc in /var/run/com.apple.security.cryptexd/mnt/*/Metal.xctoolchain; do
      [ -f "$tc/ToolchainInfo.plist" ] || continue
      id=$(${pkgs.python3}/bin/python3 -I -c '
    import plistlib, sys
    with open(sys.argv[1], "rb") as f:
        print(plistlib.load(f).get("Identifier", ""))
    ' "$tc/ToolchainInfo.plist" 2>/dev/null || true)
      found="$found''${found:+, }$tc ($id)"
      if [ "$id" = "$pin" ] && [ -z "$chosen" ]; then
        chosen=$tc
      fi
    done
    if [ -z "$chosen" ]; then
      echo "xcrun (lez_rln_module): no Metal Toolchain mount names $pin;" \
        "found: ''${found:-none}. Install it with: xcodebuild -downloadComponent MetalToolchain" >&2
      exit 1
    fi
    cand=$chosen/usr/bin/$tool
    if [ ! -x "$cand" ]; then
      echo "xcrun (lez_rln_module): $cand is missing from the pinned toolchain" >&2
      exit 1
    fi
    if [ "$tool" = metal ] && [ -n "$sdk" ]; then
      # Still under DEVELOPER_DIR, so Nix's SDK; may fail, hence optional (as LEZ's).
      sysroot=$(/usr/bin/xcrun --sdk "$sdk" --show-sdk-path 2>/dev/null || true)
      if [ -n "$sysroot" ]; then
        exec "$cand" -isysroot "$sysroot" "''${args[@]}"
      fi
    fi
    exec "$cand" "''${args[@]}"
  '';

  # LEZ flake.nix:153-183, with the three changes above.
  commonArgs = {
    inherit src;
    buildInputs = [
      pkgs.openssl
      pkgs.pcsclite
    ];
    nativeBuildInputs = [
      pkgs.pkg-config
      pkgs.clang
      pkgs.llvmPackages.libclang.lib
      pkgs.gnutar
      pkgs.python3
    ];
    LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";
    LBC_ROOT_DIR = logos-blockchain-circuits.packages.${system}.default;
    RAPIDSNARK_LIB_DIR = rust-rapidsnark.packages.${system}.rapidsnark;
    RECURSION_SRC_PATH = "${recursionZkr}";
    preBuild = ''
      export HOME=$(mktemp -d)
    ''
    + lib.optionalString isDarwin ''
      export PATH="${xcrun}/bin:$PATH"
    '';
  }
  // lib.optionalAttrs isDarwin {
    LCN_METAL_TOOLCHAIN = metalToolchain;
  };

  version = "0.3.1";

  walletFfiArgs = "-p wallet-ffi";
  walletFfiDeps = craneLib.buildDepsOnly (
    commonArgs
    // {
      pname = "lcn-lez-wallet-ffi"; # crane adds "-deps"
      inherit version;
      cargoExtraArgs = walletFfiArgs;
    }
  );
  # LEZ flake.nix:184-198: `prove` on (wallet-ffi's default features), the header, and the
  # dylib's install name.
  walletFfi = craneLib.buildPackage (
    commonArgs
    // {
      pname = "lcn-lez-wallet-ffi";
      inherit version;
      cargoArtifacts = walletFfiDeps;
      cargoExtraArgs = walletFfiArgs;
      doCheck = false;
      postInstall = ''
        mkdir -p $out/include
        cp lez/wallet-ffi/wallet_ffi.h $out/include/
      ''
      + lib.optionalString isDarwin ''
        install_name_tool -id @rpath/libwallet_ffi.dylib $out/lib/libwallet_ffi.dylib
      '';
    }
  );

  # The local sequencer (plan §5, G544, I167): features `standalone` (Bedrock mocked) and
  # `prove` (the in-process executor; without it genesis fails for want of an `r0vm`), as
  # LEZ's Dockerfile builds it. Real kernels on macOS: no kernel skip (§3.12).
  sequencerArgs = "-p sequencer_service --features sequencer_service/standalone,sequencer_service/prove --bin sequencer_service";
  sequencerDeps = craneLib.buildDepsOnly (
    commonArgs
    // {
      pname = "lcn-lez-sequencer"; # crane adds "-deps"
      inherit version;
      cargoExtraArgs = sequencerArgs;
    }
  );
  sequencer = craneLib.buildPackage (
    commonArgs
    // {
      pname = "lcn-lez-sequencer";
      inherit version;
      cargoArtifacts = sequencerDeps;
      cargoExtraArgs = sequencerArgs;
      doCheck = false;
      # The debug configuration the local runs start from (plan §5).
      postInstall = ''
        install -Dm644 lez/sequencer/service/configs/debug/sequencer_config.json \
          $out/share/lez/sequencer_config.debug.json
      '';
    }
  );
in
{
  inherit
    pkgs
    rustToolchain
    craneLib
    recursionZkr
    metalToolchain
    xcrun
    walletFfi
    walletFfiDeps
    sequencer
    sequencerDeps
    ;
  # LEZ's own `wallet_ffi` at this pin, which the Logos cache holds: named only so the
  # "ours, not LEZ's" check can compare it (§3.12, check 3). Nothing builds against it.
  lezWalletFfi = lez.packages.${system}.wallet;
  # Every derivation the pin must reach (§3.12, check 1).
  pinnedDerivations = {
    inherit
      walletFfiDeps
      walletFfi
      sequencerDeps
      sequencer
      ;
  };
}
