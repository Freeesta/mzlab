"""tools/ci_pytest_doppi.py: the 3.11 job leaves out a test file only when rust.yml runs it on the same diff (rust-wasm-guardie on main, rust-det on every run), so no test is lost."""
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


def test_a_pull_request_never_runs_the_wasm_jobs_and_main_always_does():
    """The guard files are skipped in pytest because rust-wasm-guardie runs on main (every push) and not on pull requests."""
    rust = (ROOT / ".github/workflows/rust.yml").read_text(encoding="utf-8")
    assert 'if [ "$GITHUB_EVENT_NAME" = pull_request ]; then PRW=false; else PRW=true; fi' in rust
    assert not re.search(r'wasm=\$PRW" >> "\$GITHUB_OUTPUT"; else', rust)


def test_the_determinism_test_stays_in_pytest_when_a_pull_request_skips_rust_det():
    """rust-det is skipped when a pull request cannot reach mzlab-cli (`det` of tools/ci_inputs.py): the file is then left to the pytest selection, never to nobody."""
    assert ci.to_skip(["crates/mzlab-desktop/src/main.rs"], pr=True) == [f for f in ci.DUPLICATES if f != ci.DET]
    assert ci.to_skip(["crates/mzlab-wasm/src/lib.rs"], pr=True) == [f for f in ci.DUPLICATES if f != ci.DET]
    assert ci.to_skip(["crates/mzlab-cli/src/main.rs"], pr=True) == ci.DUPLICATES == ci.to_skip(["crates/mzlab-desktop/src/main.rs"], pr=False)
    assert ci.DET in ci.DUPLICATES
