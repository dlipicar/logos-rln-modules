#!/bin/bash
# Plan §3.12 rule 1, "one pin of record" (Fable's review §12.2): on a macOS builder, the Metal
# Toolchain the flake pins (nix/lez.nix `metalToolchain`) is mounted, read from the same
# `ToolchainInfo.plist` the build's xcrun wrapper reads; the component's build is printed for
# the record only (a later build can carry the same compiler). The hosted leg's first step, and
# the Mac's before a build. Apple's tools only (the owner's exception, G549).
#
# Usage: tools/metal-toolchain-record.sh <pin>
#   pin: `nix eval --raw '<flake>#lezBuild.aarch64-darwin.metalToolchain'`
set -u
pin=${1:?the pinned identifier}
found=0
for tc in /var/run/com.apple.security.cryptexd/mnt/*/Metal.xctoolchain; do
  [ -f "$tc/ToolchainInfo.plist" ] || continue
  id=$(/usr/bin/plutil -extract Identifier raw -o - "$tc/ToolchainInfo.plist" 2>/dev/null || true)
  if [ "$id" = "$pin" ]; then
    echo "pinned: $id at $tc"
    "$tc/usr/bin/metal" --version 2>&1 | head -1
    found=1
  else
    echo "other:  ${id:-(no Identifier)} at $tc"
  fi
done
echo "Xcode: $(/usr/bin/xcodebuild -version 2>/dev/null | tr '\n' ' ')"
echo "component (for the record): $(/usr/bin/xcodebuild -showComponent MetalToolchain 2>&1 | tr '\n' ' ')"
if [ "$found" -ne 1 ]; then
  echo "no mounted Metal Toolchain names $pin; install it with: xcodebuild -downloadComponent MetalToolchain" >&2
  exit 1
fi
