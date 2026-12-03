# logos-lez-rln-module's crate (lez_rln_module 5.1.0) built directly as a native `cdylib`
# exporting `logos_lez_rln_module_MODULE_*` and `logos_lez_rln_module_CALL_*` over `logos-sdk`
# (stepSDK-plan §7.3 Offer 1).
{
  lezBuild,
  logosSdkRust,
  root,
}:
let
  pkgs = lezBuild.pkgs;
  toolchain = lezBuild.rustToolchain;
  rustPlatform = pkgs.makeRustPlatform {
    cargo = toolchain;
    rustc = toolchain;
  };
  ext = if pkgs.stdenv.hostPlatform.isDarwin then "dylib" else "so";
  libName = "liblogos_lez_rln_module.${ext}";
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
  crateDir = "logos-lez-rln-module/rust-lib";
  src = pkgs.runCommand "lcn-lez-rln-crate-src" { } ''
    mkdir -p $out/logos-lez-rln-module
    cp -r ${root + "/logos-lez-rln-module/rust-lib"} $out/${crateDir}
    cp -r ${logosSdkRust} $out/logos-lez-rln-module/logos-sdk-rust
    chmod -R u+w $out
  '';
in
{
  pname ? "lcn-lez-rln-crate",
  wallet,
  doCheck ? true,
}:
rustPlatform.buildRustPackage {
  inherit pname src doCheck;
  version = "5.1.0";
  cargoRoot = crateDir;
  buildAndTestSubdir = crateDir;
  cargoLock = {
    lockFile = root + "/logos-lez-rln-module/rust-lib/Cargo.lock";
    outputHashes = {
      "rln-layouts-0.1.0" = "sha256-QFcM8zp0rUZtMlQJUObPNXhKn2Jp/deo516ihwxtD/g=";
    };
  };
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
  RISC0_SKIP_BUILD_KERNELS = "1";
  RECURSION_SRC_PATH = "${lezBuild.recursionZkr}";
  WALLET_FFI_LIB_DIR = "${wallet}/lib";
  RUSTFLAGS = "-C linker=${cdylibLinker}";
  checkType = "debug";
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
