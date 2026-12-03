#!/usr/bin/env python3
"""A module's lost Module Host is seen: the Runtime marks the instance `error` and fails its routes
[SPEC RUNTIME §10.1].

Both modules keep `panic = "abort"`, so a panic ends the host process with SIGABRT. The test sends
that signal to the host: nothing in a shipped module panics on request, and the Runtime sees the
same end. It uses logos-sdk-rust's own hosted harness (tests/hosted/test_hosted.py), a real logosd
and the module's built library. Linux: the host is found in /proc.
"""

import argparse
import filecmp
import os
import signal
import sys
import time
from pathlib import Path

ap = argparse.ArgumentParser()
ap.add_argument("--harness", required=True, help="logos-sdk-rust's tests/hosted")
ap.add_argument("--logosd", required=True)
ap.add_argument("--logosctl", required=True)
ap.add_argument("--desc-tools", required=True)
ap.add_argument("--module", required=True)
ap.add_argument("--library", required=True)
ap.add_argument("--package", required=True, help="the module's package, for its descriptions")
ap.add_argument("--configuration", required=True, help="CBOR diagnostic notation")
ap.add_argument("--method", required=True, help="one that takes no argument and answers a value")
args = ap.parse_args()
sys.path.insert(0, args.harness)

from test_hosted import (  # noqa: E402
    DaemonSession,
    allow_cli_provider,
    app_module,
    blake3_hex,
    contract_info,
    hbytes,
)


def host_pid(session: str, library: str) -> int:
    """The Module Host that maps logosd's copy of the library. logosctl's own module has another."""
    found = []
    for p in Path("/proc").glob("[0-9]*"):
        try:
            mapped = {line.split()[-1] for line in (p / "maps").read_text().splitlines()}
        except OSError:
            continue
        copies = [m for m in mapped if m.startswith(session) and m.endswith(".so")]
        if any(filecmp.cmp(m, library, shallow=False) for m in copies):
            found.append(int(p.name))
    assert len(found) == 1, found
    return found[0]


def routes(s: DaemonSession) -> list[str]:
    code, data = s.ctl_json("route", "ls", "--module", args.module)
    assert code == 0, data
    return [r["state"] for r in data["result"]["routes"]]


library = os.path.realpath(args.library)
contracts = contract_info(args.desc_tools, f"{args.package}/{args.module}.lcnbd")
declaration = Path(args.package, "configuration-declaration.cbor").read_bytes().hex()
module = app_module(
    "m", args.module, library, blake3_hex(args.desc_tools, library), contracts, hosted=True, state_assignment="m"
)
module["configuration"] = hbytes(declaration)

s = DaemonSession(args.logosd, args.logosctl)
try:
    s.init(
        modules=[module],
        policy_rules=[allow_cli_provider(contracts[0])],
        orchestration={"restart": {"kind": "disabled"}},
    )
    value = Path(s.root, "module.diag")
    value.write_text(args.configuration)
    r = s.ctl("daemon", "config", "module-config", "m", f"@{value}")
    assert r.returncode == 0, r.stderr
    s.start()
    for step in ("start", "wait"):
        r = s.ctl("module", step, args.module, "--instance", "m")
        assert r.returncode == 0, f"{step}: {r.stdout}{r.stderr}\n{s.stderr_text()}"
    code, answer = s.ctl_json("call", args.module, args.method)
    assert code == 0 and "value" in answer["result"], answer
    assert routes(s) == ["ready"], routes(s)

    os.kill(host_pid(s.session, library), signal.SIGABRT)
    s.wait_state("m", {"error"})
    deadline = time.monotonic() + 30
    while routes(s) != ["failed"]:
        assert time.monotonic() < deadline, routes(s)
        time.sleep(0.1)
    code, answer = s.ctl_json("call", args.module, args.method)
    assert code != 0, answer
    assert s.ctl("status").returncode == 0
    s.stop()
    print(f"{args.module}: the lost host is seen")
finally:
    s.cleanup()
