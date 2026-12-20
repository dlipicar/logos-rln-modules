#!/usr/bin/env bash
# lez_rln_module's public-send test (plan §4's local gate, planning's rulings of 2026-11-27) [IMPL].
# The real library, LEZ's stock sequencer on loopback, and the driver (LEZ's core_ffi):
#
#   0. the module and the driver load one core_ffi, by store path;
#   1. the driver makes the test's account with LEZ's own code (as logos-lez-rln's mint_payer);
#   2. a scratch copy of LEZ's debug sequencer config funds it at genesis and sets a 1 s block
#      (logos-lez-rln dev.sh's two edits), with its own home and loopback gossip. The pinned
#      derivations are not touched;
#   3. the sequencer starts, and the test account holds its genesis balance: its id is right;
#   4. public_send runs the module: ready, funded by a public transfer, check_registry
#      not_deployed, register_member's typed failure, the balance unchanged, stopped, the modes;
#   4b. with the module's process gone, the driver opens the module's own wallet home and sends
#      from the payer back to the test account: the home our _init and the crate made can sign
#      and pay, and the sequencer takes its wallet_config.json (10 M gas).
#
# Usage: public-send.sh <work dir>   (made fresh; on APFS on macOS, outside the repository)
# Environment: LEZ_RLN_MODULE (the module package), LEZ_SEQUENCER (the lez-sequencer package),
# LEZ_CORE_FFI (the core-ffi package), PUBLIC_SEND_DRIVER and PUBLIC_SEND_TEST (the two
# programs here, built against them), PORT (default 13041). Needs python3 and bash.
set -euo pipefail
work=$1
port=${PORT:-13041}
url=http://127.0.0.1:$port
genesis_balance=10000000000000 # dev.sh's default
amount=1000000000
small=1000
driver=$PUBLIC_SEND_DRIVER
case $(uname -s) in
  Darwin) lib=$LEZ_RLN_MODULE/lib/liblogos_lez_rln_module.dylib ;;
  *) lib=$LEZ_RLN_MODULE/lib/liblogos_lez_rln_module.so ;;
esac
rm -rf "$work"
mkdir -p "$work"
chmod 700 "$work"
say() { echo "== $*"; }
die() {
  echo "FAIL $*"
  exit 1
}

# 0. One core_ffi.
rpaths() {
  case $(uname -s) in
    Darwin) otool -l "$1" | awk '/cmd LC_RPATH/ {getline; getline; print $2}' ;;
    *) readelf -d "$1" | sed -n 's/.*(R[UN]*PATH).*\[\(.*\)\]/\1/p' | tr ':' '\n' ;;
  esac
}
want=$LEZ_CORE_FFI/lib
for f in "$lib" "$driver"; do
  rpaths "$f" | grep -qx "$want" || die "$f does not load core_ffi from $want: $(rpaths "$f" | tr '\n' ' ')"
  if rpaths "$f" | grep -v -x "$want" | grep -q core-ffi; then
    die "$f names another core_ffi: $(rpaths "$f" | tr '\n' ' ')"
  fi
done
say "0: the module and the driver load $want"

# 1. The test's account.
read -r acct_hex acct_b58 acct_key < <("$driver" new "$work/test-wallet" "$url" 2> "$work/driver-new.log" | tail -1)
[ ${#acct_hex} -eq 64 ] && [ ${#acct_key} -eq 66 ] || die "driver new: $(tail -3 "$work/driver-new.log")"
say "1: test account $acct_hex ($acct_b58, key $acct_key)"

# 2. The scratch sequencer config.
mkdir -p "$work/seq-home"
python3 -I - "$LEZ_SEQUENCER/share/lez/sequencer_config.debug.json" "$work/sequencer.json" \
  "$work/seq-home" "$acct_key" "$genesis_balance" << 'PY'
import json, os, sys
src, dst, home, init_key, balance = sys.argv[1:6]
cfg = json.load(open(src))
cfg["home"] = home
cfg["block_create_timeout"] = "1s"
cfg.setdefault("gossip", {})["listen_addr"] = "/ip4/127.0.0.1/udp/0/quic-v1"
# Off: unset, LEZ's metrics exporter listens on 0.0.0.0:9000 (sequencer/core/src/config.rs; upstream draft 241).
cfg["metrics_address"] = None
actions = cfg.setdefault("genesis", {}).setdefault("actions", [])
actions[:] = [
    e for e in actions
    if e.get("supply_account", {}).get("recipient", {}).get("identified", {}).get("key") != init_key
]
actions.append({
    "supply_account": {
        "recipient": {"identified": {"key": init_key}},
        "balance": int(balance),
    }
})
fd = os.open(dst, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
with os.fdopen(fd, "w") as f:
    json.dump(cfg, f, indent=1)
PY
say "2: scratch config: genesis + {key: $acct_key, balance: $genesis_balance}, block_create_timeout 1s, gossip on 127.0.0.1, no metrics exporter, home $work/seq-home"

# 3. The sequencer, and the test account's genesis balance.
"$LEZ_SEQUENCER/bin/sequencer_service" "$work/sequencer.json" --home "$work/seq-home" \
  --port "$port" --listen-address 127.0.0.1 > "$work/sequencer.log" 2>&1 &
seq_pid=$!
trap 'kill $seq_pid 2>/dev/null || true; wait $seq_pid 2>/dev/null || true' EXIT
up=no
for _ in $(seq 1 120); do
  if (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null; then
    up=yes
    break
  fi
  kill -0 $seq_pid 2> /dev/null || break
  sleep 0.5
done
[ $up = yes ] || die "the sequencer did not come up: $(tail -5 "$work/sequencer.log")"
# Before the first read or send: every inet socket the sequencer holds, TCP and UDP (gossip is
# QUIC), is on loopback. One "local peer" pair each; the peer is a wildcard or loopback.
if command -v lsof > /dev/null; then
  lsof -nP -a -p $seq_pid -i | awk 'NR>1 {n = split($9, a, "->"); print a[1], (n > 1 ? a[2] : "*:*")}' > "$work/sockets"
elif command -v ss > /dev/null; then
  ss -Htuanp | grep "pid=$seq_pid," | awk '{print $5, $6}' > "$work/sockets"
else
  die "no lsof or ss to list the sequencer's sockets"
fi
python3 -I - "$work/sockets" << 'PY' || die "a socket of the sequencer is not on loopback: $(tr '\n' ' ' < "$work/sockets")"
import sys
loop = {"127.0.0.1", "[::1]", "::1"}
pairs = [l.split() for l in open(sys.argv[1]) if l.strip()]
bad = []
for local, peer in pairs:
    if local.rsplit(":", 1)[0] not in loop:
        bad.append(local)
    if not peer.endswith(":*") and peer.rsplit(":", 1)[0] not in loop:
        bad.append(peer)
sys.exit(1 if bad or not pairs else 0)
PY
say "3a: the sequencer's $(wc -l < "$work/sockets" | tr -d ' ') sockets are on loopback"
balance_of() { "$driver" balance "$1" "$2" 2>> "$work/driver.log" | tail -1; }
got=""
for _ in $(seq 1 30); do
  got=$(balance_of "$work/test-wallet" "$acct_hex" || true)
  [ "$got" = "$genesis_balance" ] && break
  sleep 1
done
[ "$got" = "$genesis_balance" ] || die "the test account holds '$got', not $genesis_balance"
say "3: sequencer up on $url; the test account holds its genesis $got"

# 4. The module.
"$PUBLIC_SEND_TEST" "$lib" "$LEZ_RLN_MODULE" "$url" "$work/state" "$driver" \
  "$work/test-wallet" "$acct_hex" "$amount" > "$work/public_send.log" 2> "$work/public_send.err" \
  || die "public_send: $(grep -E '^(PASS|FAIL)' "$work/public_send.log" | tail -3)"
grep -E '^PASS' "$work/public_send.log" | sed 's/^/   /'
payer=$(sed -n 's/^payer //p' "$work/public_send.log")
say "4: the module's part passed; payer $payer"

# 4b. The module's own home pays.
home=$work/state/wallet-home
acct_before=$(balance_of "$work/test-wallet" "$acct_hex")
"$driver" send "$home" "$payer" "$acct_hex" "$small" > "$work/send-back.log" 2>&1 \
  || die "send from the module's home: $(tail -3 "$work/send-back.log")"
want_acct=$(python3 -I -c "import sys; print(int(sys.argv[1]) + int(sys.argv[2]))" "$acct_before" "$small")
got=""
for _ in $(seq 1 60); do
  got=$(balance_of "$work/test-wallet" "$acct_hex" || true)
  [ "$got" = "$want_acct" ] && break
  sleep 1
done
[ "$got" = "$want_acct" ] || die "after the send back the test account holds '$got', not $want_acct"
payer_after=$(balance_of "$home" "$payer")
python3 -I -c "import sys; a, s, p = map(int, sys.argv[1:4]); sys.exit(0 if p <= a - s else 1)" \
  "$amount" "$small" "$payer_after" || die "the payer holds $payer_after after sending $small of $amount"
fee=$(python3 -I -c "import sys; a, s, p = map(int, sys.argv[1:4]); print(a - s - p)" "$amount" "$small" "$payer_after")
for f in "$home"/*; do
  m=$(stat -c %a "$f" 2> /dev/null || stat -f %Lp "$f")
  [ "$m" = 600 ] || die "$(basename "$f") is $m after the send back"
done
say "4b: the module's home sent $small to the test account ($(tail -1 "$work/send-back.log")); the payer holds $payer_after (fee $fee); the home's files still 0600"
say "PUBLIC SEND: PASS"
