"""Test files that rust.yml (job rust-wasm) already runs whenever it runs, so the 3.11 pytest job of test.yml can leave them out.
`python3 tools/ci_pytest_doppi.py <base sha>` writes `ignore=--ignore=tests/a.py ...` (empty when the files must run here) to $GITHUB_OUTPUT.
rust-wasm runs when the diff matches the Rust filter of rust.yml (tools/ci_inputs.py, the tool its `changes` job calls, so the two never drift); no base or a git failure keeps every test."""
import os
import re
import subprocess
import sys
from pathlib import Path

import ci_crates_toccati
import ci_inputs

ROOT = Path(__file__).resolve().parents[1]
DUPLICATES = ["tests/test_guardie_memoria.py", "tests/test_feat_wasm.py", "tests/test_flow_determinismo.py"]
# rust-wasm-guardie runs only when the diff reaches a WASM crate (the `wasm` output of rust.yml; a push to main runs none of them, so the guard files stay in pytest there); test_flow_determinismo runs in rust-det whenever rust.yml runs
WASM_ONLY = ["tests/test_guardie_memoria.py", "tests/test_feat_wasm.py"]


def rust_gira(files: list[str]) -> bool:
    """Does the diff run rust.yml? The same rule as its `changes` job: tools/ci_inputs.py (crates, toolchain, embedded and read files)."""
    return ci_inputs.rust_flags(files)["rust"] == "true"


def to_skip(files: list[str], wasm: bool = True) -> list[str]:
    """`wasm`: does the diff reach a WASM crate (tools/ci_crates_toccati.py)? Without it the guard files are not run by rust.yml, so they stay here."""
    if not rust_gira(files):
        return []
    return DUPLICATES if wasm else [f for f in DUPLICATES if f not in WASM_ONLY]


def main(argv: list[str]) -> int:
    skip: list[str] = []
    try:
        if argv and argv[0] and not re.fullmatch(r"0+", argv[0]):
            out = subprocess.run(["git", "diff", "--name-only", "--no-renames", "-z", argv[0], "HEAD"], check=True, capture_output=True, encoding="utf-8").stdout
            files = [f for f in out.split("\0") if f]
            skip = to_skip(files, os.environ.get("GITHUB_EVENT_NAME") == "pull_request" and ci_crates_toccati.reaches_wasm(argv[0], "HEAD") if rust_gira(files) else True)
    except (subprocess.CalledProcessError, OSError):
        skip = []
    line = "ignore=" + " ".join(f"--ignore={f}" for f in skip)
    print(line)
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as f:
            f.write(line + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
