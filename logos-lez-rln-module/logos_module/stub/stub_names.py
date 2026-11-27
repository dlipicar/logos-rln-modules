"""The stub's names are the crate's: the `wallet_ffi_*` functions declared in wallet.rs's
`extern "C"` block, and the ones wallet_ffi_stub.c defines, are the same set (12).
Usage: python3 -I stub_names.py <wallet.rs> <wallet_ffi_stub.c>"""

import re
import sys


def crate_names(text):
    start = text.index('extern "C" {')
    depth, i = 0, text.index("{", start)
    for j in range(i, len(text)):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                return set(re.findall(r"pub fn (wallet_ffi_\w+)\s*\(", text[i:j]))
    raise SystemExit("no end to the extern block")


def stub_names(text):
    return set(re.findall(r"^\w[\w\s\*]*?\b(wallet_ffi_\w+)\s*\(", text, re.M))


crate = crate_names(open(sys.argv[1]).read())
stub = stub_names(open(sys.argv[2]).read())
if crate != stub or len(crate) != 12:
    print("crate only:", sorted(crate - stub), "stub only:", sorted(stub - crate),
          "crate count:", len(crate))
    sys.exit(1)
print("stub-names: the 12 names match")
