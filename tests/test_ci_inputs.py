"""tools/ci_inputs.py: the path filters of rust.yml and sito-rust.yml are derived from the code, so a pull request that changes an input of the Rust tests or of the site build runs that check."""
import re
import subprocess
import sys
from functools import lru_cache
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import ci_inputs as ci  # noqa: E402
import ci_pytest_aree as aree  # noqa: E402

WORKFLOWS = ROOT / ".github/workflows"


@lru_cache(maxsize=1)
def rust_text() -> str:
    return "\n".join(p.read_text(encoding="utf-8", errors="replace") for p in (ROOT / "crates").rglob("*.rs"))


def tracked(prefix: str) -> list[str]:
    out = subprocess.run(["git", "ls-files", prefix], cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout
    return out.splitlines()


def rust(files: list[str]) -> bool:
    return ci.rust_flags(files)["rust"] == "true"


def site(files: list[str]) -> bool:
    return ci.site_flags(files)["run"] == "true"


def test_every_file_a_crate_embeds_runs_the_rust_tests():
    emb = aree.embedded()
    assert len(emb) > 50
    assert [f for f in sorted(emb) if not rust([f])] == []


def test_every_tests_file_a_crate_names_runs_the_rust_tests():
    # independent oracle: the repository path of the file appears verbatim in a crate source (`../../tests/golden/x.json`)
    text = rust_text()
    named = [f for f in tracked("tests") if f.count("/") >= 2 and f in text]
    assert len(named) > 50, "the oracle found too few files"
    assert [f for f in named if not rust([f])] == []


@pytest.mark.parametrize("f", ["tests/golden/feat/cinetica_v1.json", "mzlab/web/lang/en/errors-flow.js", "tests/dati/anal_golden.json"])
def test_the_three_files_of_the_audit_run_the_rust_tests(f):
    assert rust([f]) and ci.rust_flags([f])["rust"] == "true"


@pytest.mark.parametrize("f", ["docs/agenti/ci-fast.md", "mzlab/web/app.css", "tools/pre_pr.py", ".github/workflows/test.yml"])
def test_a_file_no_crate_reads_does_not_run_the_rust_tests(f):
    assert not rust([f])


def changes_job() -> str:
    text = (WORKFLOWS / "rust.yml").read_text(encoding="utf-8")
    return text[text.index("\n  changes:"):text.index("\n  rust-lint:")]


def test_core_follows_the_files_the_core_crates_read_and_the_golden_entry_is_alive():
    assert ci.rust_flags(["tests/golden/feat/cinetica_v1.json"]) == {"rust": "true", "core": "true"}  # mzlab-core reads it
    emb, _ = ci.crate_inputs(ci.CORE_CRATES)
    assert "docs/recipes/kinetic-lr.mzflow.json" in aree.embedded() and "docs/recipes/kinetic-lr.mzflow.json" not in emb  # embedded by a crate outside rust-core only
    assert ci.rust_flags(["docs/recipes/kinetic-lr.mzflow.json"]) == {"rust": "true", "core": "false"}
    assert ci.rust_flags(["crates/mzlab-core/src/lib.rs"])["core"] == "true" and ci.rust_flags(["crates/mzlab-feat/src/lib.rs"])["core"] == "false"
    assert "tests/golden/" not in changes_job()  # no hand-typed entry left to go dead


def test_a_file_a_crate_reads_reaches_the_crate_that_misc_a_depends_on():
    assert "mzlab-cli" in ci.crates_reading(["mzlab/web/lang/en/errors-flow.js"])
    assert "mzlab-core" in ci.crates_reading(["tests/golden/feat/cinetica_v1.json"])
    assert ci.crates_reading(["docs/agenti/ci-fast.md"]) == set()


@pytest.mark.parametrize("f", [
    "tools/moduli/chem.toml", "tools/moduli.py", "tools/cargo_wasm.sh", "tools/prepara_sito.py", "rust-toolchain.toml", "vendor/x/lib.rs", ".cargo/config.toml",
    "docs/schemi/steps-1.json", "tools/ci_inputs.py", ".github/workflows/sito-rust.yml",
])
def test_the_site_inputs_of_the_audit_run_the_site_checks(f):
    assert site([f])


def test_every_tool_the_site_steps_call_runs_the_site_checks():
    wf = (WORKFLOWS / "sito-rust.yml").read_text(encoding="utf-8")
    called = sorted(set(re.findall(r"tools/[\w.-]+\.(?:py|sh)", wf)))
    assert len(called) > 8 and [f for f in called if not site([f])] == []
    assert {"tools/moduli.py", "tools/prepara_sito.py", "tools/build_site.py"} <= ci.tool_closure()  # prepara_sito is only imported by a `python3 -c` step


@pytest.mark.parametrize("f", ["docs/agenti/ci-fast.md", "tools/pre_pr.py", "tests/test_ci_inputs.py", ".github/workflows/test.yml"])
def test_a_file_the_site_never_reads_does_not_run_the_site_checks(f):
    assert not site([f])


def test_an_empty_diff_and_a_git_failure_are_handled(capsys):
    assert not rust([]) and not site([])
    assert ci.main(["rust", "0" * 40, "0" * 40]) == 0
    assert "rust=true" in capsys.readouterr().out  # an unknown commit runs every Rust job
    assert ci.main(["site", "nope", "nope"]) == 0
    assert "run=true" in capsys.readouterr().out
    assert ci.main(["bogus"]) == 2


def test_the_workflows_call_the_tool_instead_of_a_typed_filter():
    rs = (WORKFLOWS / "rust.yml").read_text(encoding="utf-8")
    st = (WORKFLOWS / "sito-rust.yml").read_text(encoding="utf-8")
    assert 'python3 tools/ci_inputs.py rust "$BASE" "$GITHUB_SHA"' in rs
    assert 'python3 tools/ci_inputs.py site "$BASE" "$GITHUB_SHA"' in st
    assert "rust=false" not in changes_job() and "core=false" not in changes_job()  # nothing typed by hand: the tool prints both flags


@pytest.mark.parametrize("path", [p for p in sorted(WORKFLOWS.glob("*.yml"))] + [ROOT / "tools" / n for n in ("ci_inputs.py", "ci_pytest_aree.py", "ci_pytest_doppi.py", "ci_crates_toccati.py")], ids=lambda p: p.name)
def test_every_changed_file_diff_ignores_renames(path):
    for line in path.read_text(encoding="utf-8").splitlines():
        if re.search(r"git diff\b.*--name-only|\"git\", \"diff\"", line):
            assert "--no-renames" in line, f"{path.name}: {line.strip()[:100]}"


def test_a_moved_file_counts_at_its_old_and_its_new_path(tmp_path):
    def git(*a):
        subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *a], cwd=tmp_path, check=True, capture_output=True)
    git("init", "-q")
    body = "fn main() {}\n" * 40  # similar enough for git to see a rename
    (tmp_path / "crates/x/src").mkdir(parents=True)
    (tmp_path / "crates/x/src/lib.rs").write_text(body)
    git("add", "-A")
    git("commit", "-qm", "a")
    base = subprocess.run(["git", "rev-parse", "HEAD"], cwd=tmp_path, check=True, capture_output=True, encoding="utf-8").stdout.strip()
    (tmp_path / "docs").mkdir()
    git("mv", "crates/x/src/lib.rs", "docs/lib.rs")
    git("commit", "-qm", "b")
    import os
    cwd = os.getcwd()
    os.chdir(tmp_path)
    try:
        assert sorted(ci.changed(base, "HEAD")) == ["crates/x/src/lib.rs", "docs/lib.rs"]
    finally:
        os.chdir(cwd)
