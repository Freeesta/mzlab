"""tools/ci_pytest_doppi.py: the 3.11 job leaves out a test file only when rust.yml (rust-wasm) runs it on the same diff, so no test is lost."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import ci_pytest_doppi as ci  # noqa: E402


def test_a_rust_change_skips_the_files_rust_yml_runs():
    assert ci.to_skip(["crates/mzlab-core/src/lib.rs", "docs/x.md"]) == ci.DUPLICATES
    assert ci.to_skip(["Cargo.lock"]) == ci.DUPLICATES


def test_no_rust_change_keeps_every_test():
    assert ci.to_skip(["mzlab/web/shell.js", "docs/x.md", "tools/verifica.py"]) == []
    assert ci.to_skip([]) == []


def test_every_skipped_file_exists_and_is_run_by_rust_yml():
    rust = (ROOT / ".github/workflows/rust.yml").read_text(encoding="utf-8")
    for f in ci.DUPLICATES:
        assert (ROOT / f).is_file(), f
        assert re.search(r"pytest[^\n]*" + re.escape(f), rust), f"rust.yml does not run {f}"


def test_the_files_that_trigger_rust_yml_also_trigger_the_skip():
    assert ci.rust_gira(["tests/test_feat_wasm.py"]) and ci.rust_gira([".github/workflows/rust.yml"])


def test_a_file_the_crates_read_runs_rust_yml_and_skips_the_duplicates():
    assert ci.to_skip(["tests/golden/feat/cinetica_v1.json"]) == ci.DUPLICATES
    assert ci.to_skip(["mzlab/web/lang/en/errors-flow.js"]) == ci.DUPLICATES


def test_without_a_wasm_crate_in_the_diff_the_guard_files_stay_in_pytest():
    """rust-wasm-guardie runs only when the diff reaches a WASM crate; test_flow_determinismo (rust-det) is still run by rust.yml and skipped here."""
    assert ci.to_skip(["crates/mzlab-cli/src/main.rs"], wasm=False) == ["tests/test_flow_determinismo.py"]
    assert ci.to_skip(["mzlab/web/shell.js"], wasm=False) == []


def test_the_wasm_filter_of_rust_yml_lists_the_crates_of_the_guards_and_the_graph_check():
    import ci_crates_toccati as t
    rust = (ROOT / ".github/workflows/rust.yml").read_text(encoding="utf-8")
    line = next(l for l in rust.splitlines() if '"wasm=true"' in l and "grep -qE" in l)
    inner = re.search(r"' mzlab-\((.*?)\) '", line).group(1).split("|")
    assert sorted("mzlab-" + n for n in inner) == sorted(t.WASM_CRATES)
