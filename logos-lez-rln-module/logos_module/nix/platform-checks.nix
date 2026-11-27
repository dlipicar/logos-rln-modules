# Plan §3.12 rule 1's checks, on macOS (Fable's review §12.2), as Nix checks. Three read
# derivation files, never their outputs, so they build nothing of LEZ's; the third reads the
# module library's load commands. The fourth, "one pin of record", reads the system and is
# tools/metal-toolchain-record.sh.
{
  pkgs,
  # nix/lez.nix's result and the module package (nix/module.nix).
  lezBuild,
  package,
}:
let
  lib = pkgs.lib;
  pin = lezBuild.metalToolchain;
  # Each pinned derivation's `.drv` file, as a string that depends on that file only.
  drvFile = d: builtins.unsafeDiscardOutputDependency d.drvPath;
  pinned = lib.mapAttrsToList (name: d: "${name}=${drvFile d}") lezBuild.pinnedDerivations;
  wrapperDrv = drvFile lezBuild.xcrun;
  # LEZ's own `wallet_ffi` path, with no dependency on it: nothing here fetches it.
  lezPath = builtins.unsafeDiscardStringContext lezBuild.lezWalletFfi.outPath;
  ours = lezBuild.walletFfi;
  libName = "liblogos_lez_rln_module.dylib";
  cctools = pkgs.cctools or pkgs.darwin.cctools;
in
{
  # 1. The pin is hashed: every derivation the recipe makes holds the pinned identifier.
  lez-rln-module-metal-pin-hashed = pkgs.runCommand "lez-rln-module-metal-pin-hashed" { } ''
    for entry in ${lib.escapeShellArgs pinned}; do
      name=''${entry%%=*} drv=''${entry#*=}
      if ! grep -qF ${lib.escapeShellArg pin} "$drv"; then
        echo "$name ($drv) does not hold the Metal Toolchain pin ${pin}" >&2
        exit 1
      fi
      # Through the wrapper too: the derivation names our xcrun.
      if ! grep -qF ${lib.escapeShellArg "${lezBuild.xcrun}"} "$drv"; then
        echo "$name ($drv) does not use the pinned xcrun ${lezBuild.xcrun}" >&2
        exit 1
      fi
      echo "$name: pin and wrapper hashed"
    done
    grep -qF ${lib.escapeShellArg pin} ${wrapperDrv}
    touch $out
  '';

  # 3. Our derivation, not LEZ's: the module's `wallet_ffi` is our build, and the library loads
  #    it from our path.
  lez-rln-module-wallet-ffi-ours = pkgs.runCommand "lez-rln-module-wallet-ffi-ours" { } ''
    if [ ${lib.escapeShellArg "${ours}"} = ${lib.escapeShellArg lezPath} ]; then
      echo "the module's wallet_ffi is LEZ's own derivation (${lezPath})" >&2
      exit 1
    fi
    rpaths=$(${cctools}/bin/otool -l ${package}/lib/${libName} \
      | awk '/cmd LC_RPATH/ {getline; getline; print $2}')
    echo "LC_RPATH: $rpaths"
    if [ "$rpaths" != ${lib.escapeShellArg "${ours}/lib"} ]; then
      echo "the library's rpath is not our wallet_ffi's (${ours}/lib)" >&2
      exit 1
    fi
    ${cctools}/bin/otool -L ${package}/lib/${libName} \
      | grep -qF '@rpath/libwallet_ffi.dylib'
    touch $out
  '';

  # 4. No `/usr/bin` on the path: no pinned derivation names /usr/bin, and the wrapper names it
  #    only as /usr/bin/xcrun, the one system tool (LEZ flake.nix:138, :151).
  lez-rln-module-no-usr-bin = pkgs.runCommand "lez-rln-module-no-usr-bin" { } ''
    for entry in ${lib.escapeShellArgs pinned}; do
      name=''${entry%%=*} drv=''${entry#*=}
      if grep -qF /usr/bin "$drv"; then
        echo "$name ($drv) names /usr/bin:" >&2
        grep -oF /usr/bin "$drv" | head >&2
        exit 1
      fi
    done
    # A path that starts at /usr/bin; `$chosen/usr/bin/$tool` is the pinned toolchain's own.
    script=${lezBuild.xcrun}/bin/xcrun
    left=$(grep -oE '(^|[[:space:]"'"'"'=(])/usr/bin[^[:space:]"'"'"';)]*' "$script" \
      | sed -E 's/^[[:space:]"'"'"'=(]//' | grep -vx /usr/bin/xcrun || true)
    grep -qE '(^|[[:space:]"'"'"'=(])/usr/bin/xcrun' "$script"
    if [ -n "$left" ]; then
      echo "the xcrun wrapper names other system tools: $left" >&2
      exit 1
    fi
    touch $out
  '';
}
