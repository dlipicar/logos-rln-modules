# logos-rln-module's crate (rln_module 0.12.0) built directly as a native `cdylib`
# exporting `logos_rln_module_MODULE_*` and `logos_rln_module_CALL_*` over `logos-sdk`
# (stepSDK-plan §7.3 Offer 1).
{
  lez,
  logosSdkRust,
  system,
  root,
}:
let
  inherit (lez.inputs) nixpkgs logos-nix rust-overlay;
  pkgs = import nixpkgs {
    inherit system;
    overlays = logos-nix.lib.nativeOverlays ++ [ rust-overlay.overlays.default ];
  };
  toolchain = pkgs.rust-bin.stable.latest.default;
  rustPlatform = pkgs.makeRustPlatform {
    cargo = toolchain;
    rustc = toolchain;
  };
  ext = if pkgs.stdenv.hostPlatform.isDarwin then "dylib" else "so";
  libName = "liblogos_rln_module.${ext}";
  # Strip rustc's auto-generated cdylib export list (`*/list`) so the canonical
  # `.map`/`.exports` passed by `build.rs` is the sole version script (prevents
  # transitive `#[no_mangle]` symbols like `rln`'s `ffi_*` from leaking).
  cdylibLinker = pkgs.writeShellScript "logos-cdylib-cc" ''
    args=()
    prev=
    for a in "$@"; do
      case "$a" in
        -Wl,--version-script=*/list|-Wl,-exported_symbols_list,*/list) ;;
        *)
          # On macOS rustc gives the option and its list as two arguments.
          if [[ $prev == -Wl,-exported_symbols_list && $a == -Wl,*/list ]]; then
            unset 'args[-1]'
          else
            args+=("$a")
          fi
          ;;
      esac
      prev=$a
    done
    exec ${pkgs.stdenv.cc}/bin/cc "''${args[@]}"
  '';
  crateDir = "logos-rln-module/rust-lib";
  src = pkgs.runCommand "lcn-rln-crate-src" { } ''
    mkdir -p $out/logos-rln-module
    cp -r ${root + "/logos-rln-module/rust-lib"} $out/${crateDir}
    cp -r ${logosSdkRust} $out/logos-rln-module/logos-sdk-rust
    chmod -R u+w $out
  '';
in
rustPlatform.buildRustPackage {
  pname = "lcn-rln-crate";
  version = "0.12.0";
  inherit src;
  cargoRoot = crateDir;
  buildAndTestSubdir = crateDir;
  cargoLock.lockFile = root + "/logos-rln-module/rust-lib/Cargo.lock";
  cargoBuildFlags = [ "--lib" ];
  nativeBuildInputs = with pkgs; [
    pkg-config
    perl
    protobuf
    cmake
    python3
    clang
  ];
  dontUseCmakeConfigure = true;
  RUSTFLAGS = "-C linker=${cdylibLinker}";
  checkType = "debug";
  # Keep `panic = "unwind"`, debug assertions, and overflow checks from `dev`, while
  # optimizing Argon2id (64 MiB x 3 in `lazy_auto_unlock`) and arkworks Groth16 so
  # `on_context_ready` finishes well within READY_TIMEOUT_MS (10 s) on aarch64-darwin.
  CARGO_PROFILE_DEV_OPT_LEVEL = "2";
  doCheck = true;
  preCheck = ''
    export HOME=$(mktemp -d)
  '';
  installPhase = ''
    runHook preInstall
    mkdir -p $out/lib
    find . -path '*/release/${libName}' -exec cp {} $out/lib/${libName} \;
    test -f $out/lib/${libName}
    runHook postInstall
  '';
}
