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


def test_rust_det_runs_on_main_only_like_the_guards():
    """The determinism test is skipped in the pull request pytest because rust-det runs it on every push to main that reaches a Rust input."""
    import ci_inputs
    assert ci_inputs.job_flags(["crates/mzlab-cli/src/main.rs"], True)["det"] == "false" and ci_inputs.job_flags(["crates/mzlab-cli/src/main.rs"], False)["det"] == "true"
    rust = (ROOT / ".github/workflows/rust.yml").read_text(encoding="utf-8")
    assert "if: needs.changes.outputs.rust == 'true' && needs.changes.outputs.det == 'true'" in rust
