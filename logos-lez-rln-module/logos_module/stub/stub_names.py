"""The stub's names are the crate's: the `wallet_ffi_*` and `primitives_ffi_*` functions declared
in wallet.rs's `extern "C"` block, and the ones wallet_ffi_stub.c defines, are the same set (14).
Usage: python3 -I stub_names.py <wallet.rs> <wallet_ffi_stub.c>"""

import re
import sys

FFI_NAME = r"(?:wallet_ffi_|primitives_ffi_)\w+"


def crate_names(text):
    start = text.index('extern "C" {')
    depth, i = 0, text.index("{", start)
    for j in range(i, len(text)):
        if text[j] == "{":
            depth += 1
        elif text[j] == "}":
            depth -= 1
            if depth == 0:
                return set(re.findall(rf"pub fn ({FFI_NAME})\s*\(", text[i:j]))
    raise SystemExit("no end to the extern block")


def stub_names(text):
    return set(re.findall(rf"^\w[\w\s\*]*?\b({FFI_NAME})\s*\(", text, re.M))


crate = crate_names(open(sys.argv[1]).read())
stub = stub_names(open(sys.argv[2]).read())
if crate != stub or len(crate) != 14:
    print("crate only:", sorted(crate - stub), "stub only:", sorted(stub - crate),
          "crate count:", len(crate))
    sys.exit(1)
print("stub-names: the 14 names match")
