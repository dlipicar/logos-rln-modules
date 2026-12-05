# The body of `nix run .#test-ios` (nix/mobile.nix sets buildSim, buildDevice, mobile and list): the
# crate's tests on an iOS simulator (mobile plan M2.3). Needs Xcode with an iOS simulator runtime.
# Builds the tests under the `mobile` profile for the arm64 simulator, and for arm64 devices (built
# and checked, not run); creates a simulator, runs each test the list says runs, and deletes the
# simulator. Exits 0 only when each of them ran and passed (nix/rust_mobile_tests.py).
#
# The simulator's runner in logos-sdk-common (`nix/test-ios.sh`) builds Nim suites itself, so its
# simulator steps are repeated here, for programs that are built already.
#
# Usage: test-ios [PATTERN]   the tests whose name, `<test>-mobile`, contains PATTERN.

pattern="${1:-}"
selection=(--list "$list" --platform ios --variants mobile --pattern="$pattern")
planned=$("${mobile[@]}" plan "${selection[@]}")
if [ -z "$planned" ]; then
  echo "test-ios: no test to run" >&2
  exit 1
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/lcn-rln-ios-XXXXXX")
udid=""
cleanup() {
  if [ -n "$udid" ]; then
    /usr/bin/xcrun simctl shutdown "$udid" >/dev/null 2>&1 || true
    /usr/bin/xcrun simctl delete "$udid" >/dev/null 2>&1 || true
  fi
  rm -rf "$work"
}
trap cleanup EXIT

"$buildSim" "$work/built-sim"
"$buildDevice" "$work/built-device"
mkdir "$work/sim"
for t in "$work/built-sim"/*; do
  cp "$t" "$work/sim/$(basename "$t")-mobile"
done

# The static check: each program is arm64 for its platform (LC_BUILD_VERSION platform 7 is the
# simulator, 2 a device), for iOS 15.0 and later.
check() { # check DIR PLATFORM
  local b
  for b in "$1"/*; do
    if ! /usr/bin/otool -l "$b" | grep -A4 LC_BUILD_VERSION | grep -qE "platform $2$" ||
      ! /usr/bin/otool -l "$b" | grep -A4 LC_BUILD_VERSION | grep -qE "minos 15\.0$"; then
      echo "test-ios: $b is not for platform $2 and iOS 15.0" >&2
      exit 1
    fi
  done
}
check "$work/built-sim" 7
check "$work/built-device" 2

# The newest iOS runtime installed, and the first iPhone it supports.
runtimes=$(/usr/bin/xcrun simctl list runtimes -j)
runtime=$(jq -r '[.runtimes[] | select(.isAvailable and (.identifier | test("SimRuntime\\.iOS-[0-9]+-[0-9]+$")))]
  | sort_by(.version | split(".") | map(tonumber)) | last | .identifier // empty' <<<"$runtimes")
if [ -z "$runtime" ]; then
  echo "test-ios: no iOS simulator runtime; run: xcodebuild -downloadPlatform iOS" >&2
  exit 1
fi
device=$(jq -r --arg r "$runtime" '.runtimes[] | select(.identifier == $r)
  | [.supportedDeviceTypes[] | select(.productFamily == "iPhone")] | first | .identifier // empty' <<<"$runtimes")
udid=$(/usr/bin/xcrun simctl create "logos-rln-module-test-$$" "$device" "$runtime")
echo "test-ios: booting $device on $runtime ($udid)" >&2
/usr/bin/xcrun simctl boot "$udid"
# A first boot can stall in data migration while launchd already runs spawned programs, which is all
# the tests need (as in logos-sdk-common's runner).
if ! timeout 300 /usr/bin/xcrun simctl bootstatus "$udid" -b >/dev/null; then
  echo "test-ios: the simulator did not report booted within 300 s; running the tests anyway" >&2
fi

# A simulator sees the host's files: what a test writes goes under its own TMPDIR, emptied first.
mkdir "$work/logs"
while read -r name; do
  echo "=== $name"
  rm -rf "$work/tmp"
  mkdir "$work/tmp"
  status=0
  SIMCTL_CHILD_TMPDIR="$work/tmp/" /usr/bin/xcrun simctl spawn "$udid" "$work/sim/$name" </dev/null 2>&1 |
    tee "$work/logs/$name.log" || status=$?
  printf '\nLCN_EXIT=%s\n' "$status" >>"$work/logs/$name.log"
done <<<"$planned"

"${mobile[@]}" report "${selection[@]}" --logs "$work/logs" --built "$work/sim"
