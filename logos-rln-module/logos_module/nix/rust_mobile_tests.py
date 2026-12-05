#!/usr/bin/env python3
"""Which of the crate's tests run on a phone, and whether a phone run ran them (mobile plan M2.3).

    python3 -I nix/rust_mobile_tests.py plan --list FILE --platform P --variants V... [--pattern TEXT]
    python3 -I nix/rust_mobile_tests.py report --list FILE --platform P --variants V... [--pattern TEXT]
                                                 --logs DIR --built DIR [--replaced SUITE]...
    python3 -I nix/rust_mobile_tests.py --self-test

The two commands logos-sdk-common's `nix/test-android.sh` calls (its `mobile`), for Rust tests: common's
`tools/mobile.py` reads unittest2's output, and a Rust test prints libtest's. The list
(`nix/mobile.list`) has common's form: one verdict per test executable (a Cargo test target: the
library's own tests, `logos_rln_module`, and each file under `rust-lib/tests/`) and platform,

    <platforms> <suite> run
    <platforms> <suite> skip <reason>

A run runs what `plan` prints, `<suite>-<variant>` one a line, and keeps each one's output in
`<logs>/<suite>-<variant>.log`, whose last line is `LCN_EXIT=<status>`. `report` prints each suite's
counts and the lines a test printed that start with `M2.3 ` (the proof's time and memory), and fails,
naming the suite, for each planned suite that did not run to its end, that failed, or that passed no
test, and for each test the run built (`--built`, files named `<suite>-<variant>`) that the list has no
line for.
"""

import argparse
import pathlib
import re
import sys
import tempfile

PLATFORMS = ("android", "ios")
RESULT = re.compile(
    r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out"
)
CASE = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)")
EXIT = re.compile(r"LCN_EXIT=(\d+)")


def read_list(text):
    """The verdicts, {platform: {suite: None to run, or the reason to skip}}, and the problems."""
    verdicts = {p: {} for p in PLATFORMS}
    problems = []
    for number, line in enumerate(text.splitlines(), 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        words = line.split(None, 3)
        where = f"line {number}"
        if len(words) < 3 or words[2] not in ("run", "skip") or (words[2] == "run" and len(words) > 3):
            problems.append(f"{where}: not `<platforms> <suite> run` or `<platforms> <suite> skip <reason>`")
            continue
        if words[2] == "skip" and len(words) < 4:
            problems.append(f"{where}: {words[1]} is skipped without a reason")
            continue
        for platform in words[0].split(","):
            if platform not in PLATFORMS:
                problems.append(f"{where}: no platform {platform}")
            elif words[1] in verdicts[platform]:
                problems.append(f"{where}: a second verdict for {words[1]} on {platform}")
            else:
                verdicts[platform][words[1]] = words[3] if words[2] == "skip" else None
    return verdicts, problems


def planned(verdicts, platform, variants, pattern):
    return [
        f"{suite}-{variant}"
        for suite, reason in sorted(verdicts[platform].items())
        if reason is None
        for variant in variants
        if pattern in f"{suite}-{variant}"
    ]


def read_log(text):
    """What a suite's log says: (exit status or None, [results], [failed cases], [M2.3 lines])."""
    status = None
    results, failed, notes = [], [], []
    for line in text.splitlines():
        line = line.rstrip("\r")
        m = EXIT.fullmatch(line.strip())
        if m:
            status = int(m.group(1))
        m = RESULT.search(line)
        if m:
            results.append((m.group(1), *map(int, m.group(2, 3, 4))))
        m = CASE.match(line)
        if m and m.group(2) == "FAILED":
            failed.append(m.group(1))
        if line.startswith("M2.3 "):
            notes.append(line)
    return status, results, failed, notes


def report(verdicts, platform, variants, pattern, logs, built, replaced):
    """The summary's lines, and the problems."""
    lines, problems = [], []
    for name in planned(verdicts, platform, variants, pattern):
        log = logs / f"{name}.log"
        if not log.exists():
            problems.append(f"{name}: did not run")
            continue
        status, results, failed, notes = read_log(log.read_text(errors="replace"))
        if status is None:
            problems.append(f"{name}: did not run to its end")
            continue
        passed = sum(r[1] for r in results)
        nfailed = sum(r[2] for r in results)
        ignored = sum(r[3] for r in results)
        lines.append(f"{name}: {passed} passed, {nfailed} failed, {ignored} ignored, exit {status}")
        lines.extend(f"  {n}" for n in notes)
        if status != 0 or nfailed or any(r[0] != "ok" for r in results) or failed:
            problems.append(f"{name}: failed (exit {status}){''.join(' ' + f for f in failed)}")
        elif not results or passed == 0:
            problems.append(f"{name}: passed no test")
    for suite, reason in sorted(verdicts[platform].items()):
        if reason is not None:
            lines.append(f"{suite}: skipped on {platform}: {reason}")
    for f in sorted(built.iterdir()) if built else []:
        suite = next((f.name[: -len(v) - 1] for v in variants if f.name.endswith(f"-{v}")), f.name)
        if suite not in verdicts[platform]:
            problems.append(f"{f.name}: built, and the list has no line for {suite} on {platform}")
    for suite in replaced:
        lines.append(f"the device was replaced while {suite} ran")
    return lines, problems


def self_test():
    verdicts, problems = read_list(
        "# c\nandroid,ios a run\nandroid b skip why\nios b run\nandroid c\nandroid a run\n"
    )
    assert problems == ["line 5: not `<platforms> <suite> run` or `<platforms> <suite> skip <reason>`",
                        "line 6: a second verdict for a on android"], problems
    assert planned(verdicts, "android", ["mobile"], "") == ["a-mobile"]
    assert planned(verdicts, "ios", ["mobile"], "b-") == ["b-mobile"]
    ok = "test x::y ... ok\nM2.3 proof: 1 ms\ntest result: ok. 3 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1s\n\nLCN_EXIT=0\n"
    assert read_log(ok) == (0, [("ok", 3, 0, 1)], [], ["M2.3 proof: 1 ms"])
    with tempfile.TemporaryDirectory() as d:
        logs, built = pathlib.Path(d, "logs"), pathlib.Path(d, "bin")
        logs.mkdir()
        built.mkdir()
        (built / "a-mobile").touch()
        (built / "z-mobile").touch()
        (logs / "a-mobile.log").write_text(ok)
        lines, problems = report(verdicts, "android", ["mobile"], "", logs, built, [])
        assert problems == ["z-mobile: built, and the list has no line for z on android"], problems
        assert lines[:2] == ["a-mobile: 3 passed, 0 failed, 1 ignored, exit 0", "  M2.3 proof: 1 ms"], lines
        (logs / "a-mobile.log").write_text(ok.replace("LCN_EXIT=0", ""))
        assert report(verdicts, "android", ["mobile"], "", logs, None, [])[1] == ["a-mobile: did not run to its end"]
        (logs / "a-mobile.log").write_text("running 0 tests\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\nLCN_EXIT=0\n")
        assert report(verdicts, "android", ["mobile"], "", logs, None, [])[1] == ["a-mobile: passed no test"]
        (logs / "a-mobile.log").write_text("test a::b ... FAILED\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\nLCN_EXIT=101\n")
        assert report(verdicts, "android", ["mobile"], "", logs, None, [])[1] == ["a-mobile: failed (exit 101) a::b"]
        (logs / "a-mobile.log").unlink()
        assert report(verdicts, "android", ["mobile"], "", logs, None, [])[1] == ["a-mobile: did not run"]
    print("self-test ok")


def main():
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    ap = argparse.ArgumentParser()
    ap.add_argument("command", choices=["plan", "report"])
    ap.add_argument("--list", type=pathlib.Path, required=True)
    ap.add_argument("--platform", choices=PLATFORMS, required=True)
    ap.add_argument("--variants", nargs="+", required=True)
    ap.add_argument("--pattern", default="")
    ap.add_argument("--logs", type=pathlib.Path)
    ap.add_argument("--built", type=pathlib.Path)
    ap.add_argument("--replaced", action="append", default=[])
    a = ap.parse_args()
    verdicts, problems = read_list(a.list.read_text())
    if problems:
        for p in problems:
            print(f"rust_mobile_tests: {a.list}: {p}", file=sys.stderr)
        return 1
    if a.command == "plan":
        for name in planned(verdicts, a.platform, a.variants, a.pattern):
            print(name)
        return 0
    lines, problems = report(verdicts, a.platform, a.variants, a.pattern, a.logs, a.built, a.replaced)
    print(f"== {a.platform}: the crate's tests")
    for line in lines:
        print(line)
    for p in problems:
        print(f"FAIL {p}")
    print(f"== {len(problems)} problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
