"""The library find in the site: `Finder` of the library .wasm (mzlab-lib-wasm, through Node: tests/libfind_wasm_node.js) gives the bytes of `mzlab_lib::find::find_text` and of the app's
`libfind` rpc op on synthetic libraries (crates/mzlab-desktop/tests/parity_libfind.rs runs them and takes the .wasm leg from MZLAB_LIBFIND_WASM_PKG).
Skipped on a machine without cargo, wasm-bindgen or node; in CI (GITHUB_ACTIONS) those are required and a missing one fails. Run by the `rest` shards of test.yml."""
import os
import subprocess
from pathlib import Path

from cargo_util import run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


def test_the_site_and_the_app_give_the_same_find_as_the_native_rule(tmp_path):
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(tmp_path / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-lib-wasm")))
    r = subprocess.run(["cargo", "test", "--locked", "-p", "mzlab-desktop", "--test", "parity_libfind"], cwd=ROOT, capture_output=True, encoding="utf-8", env={**os.environ, "MZLAB_LIBFIND_WASM_PKG": str(tmp_path / "pkg")})
    assert r.returncode == 0, f"cargo test exited {r.returncode}:\n{r.stdout[-3000:]}\n{r.stderr[-6000:]}"
    assert "2 passed" in r.stdout, r.stdout[-2000:]
