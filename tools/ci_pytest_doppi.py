"""Test files that rust.yml already runs on the same diff (rust-det; rust-wasm-guardie on main), so the 3.11 pytest job of test.yml can leave them out.
`python3 tools/ci_pytest_doppi.py <base sha>` writes `ignore=--ignore=tests/a.py ...` (empty when the files must run here) to $GITHUB_OUTPUT.
rust.yml runs when the diff matches its Rust filter (tools/ci_inputs.py, the tool its `changes` job calls, so the two never drift); the determinism test is left out only when rust-det
runs too (its `det` flag: a pull request that cannot reach mzlab-cli skips that job). No base or a git failure keeps every test."""
import os
import re
import subprocess
import sys
from pathlib import Path

import ci_inputs

ROOT = Path(__file__).resolve().parents[1]
DET = "tests/test_flow_determinismo.py"   # run by rust-det
DUPLICATES = ["tests/test_guardie_memoria.py", "tests/test_feat_wasm.py", DET]
# rust-wasm-guardie runs on main only (a pull request skips it: never red in 3 weeks), so these guard files are left out of the pull request pytest too whenever rust.yml runs; main runs them there


def rust_gira(files: list[str]) -> bool:
    """Does the diff run rust.yml? The same rule as its `changes` job: tools/ci_inputs.py (crates, toolchain, embedded and read files)."""
    return ci_inputs.rust_flags(files)["rust"] == "true"


def to_skip(files: list[str], pr: bool = False) -> list[str]:
    if not rust_gira(files):
        return []
    det = ci_inputs.job_flags(files, pr)["det"] == "true"
    return [f for f in DUPLICATES if f != DET or det]


def main(argv: list[str]) -> int:
    skip: list[str] = []
    try:
        if argv and argv[0] and not re.fullmatch(r"0+", argv[0]):
            out = subprocess.run(["git", "diff", "--name-only", "--no-renames", "-z", argv[0], "HEAD"], check=True, capture_output=True, encoding="utf-8").stdout
            files = [f for f in out.split("\0") if f]
            skip = to_skip(files, os.environ.get("GITHUB_EVENT_NAME") == "pull_request")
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
