"""The quick round of pytest: the test files that need no Rust build and take seconds (size caps, catalogues, inventories, the tools' own tests).
`python3 tools/ci_quick_tests.py` prints them one per line; `--run` runs them (on every core when pytest-xdist is installed) and exits with pytest's code;
`--run --docs` runs the documents' tests instead (the list of tools/ci_solo_doc.py, what a documents-only pull request runs).
`--run --without-docs` leaves those files to the required rest-a shard on a documents-only PR.
Used by the `quick tests` job of test.yml, which starts with the heavy jobs and stops the run of a pull request when one of these is red (the shards would
end red for the same reason, 20 minutes and 60 runner-minutes later), and by tools/pre_pr.py, so the same reds show before a push.
Derived from the sources: a file is quick when it does not call cargo (tools/ci_pytest_aree.py), is neither in tools/pytest_lenti.txt (5 s or more)
nor in tools/pytest_solo_311.txt, and is not one of the modules tests/conftest.py builds the Rust readers for. The shards still run every test: this round
takes nothing out of them."""
import importlib.util
import re
import subprocess
import sys
from pathlib import Path

import ci_pytest_aree as aree
import ci_solo_doc

ROOT = Path(__file__).resolve().parents[1]


def listed(name: str) -> set[str]:
    """The test files named in a list of tools/ (first word of each line, without a `::test` suffix)."""
    lines = aree.read(ROOT / "tools" / name).splitlines()
    return {ln.split()[0].split("::")[0] for ln in lines if ln.strip() and not ln.startswith("#")}


def conftest_builds() -> set[str]:
    """The test files tests/conftest.py builds the .wasm of the readers for (the keys of its `_IMPORT_TESTS`): no cargo in their own source, a build all the same."""
    m = re.search(r"^_IMPORT_TESTS = \{.*?\}\}$", aree.read(ROOT / "tests" / "conftest.py"), re.M | re.S)
    return {f"tests/{k}.py" for k in re.findall(r'"(test_\w+)":', m.group(0))} if m else set()


def files() -> list[str]:
    slow = listed("pytest_lenti.txt") | listed("pytest_solo_311.txt") | conftest_builds()
    out = []
    for p in sorted((ROOT / "tests").glob("test_*.py")):
        rel = p.relative_to(ROOT).as_posix()
        if rel not in slow and not aree.calls_cargo(p):
            out.append(rel)
    return out


def command(docs: bool = False, *, without_docs: bool = False) -> list[str]:
    """pytest on the quick files (or on the documents' tests); one worker per core when pytest-xdist is there, a file kept in one worker as in the shards."""
    cmd = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider"]
    if importlib.util.find_spec("xdist"):
        cmd += ["-n", "auto", "--dist", "loadfile"]
    document_files = [f"tests/{t}.py" for t in ci_solo_doc.PYTEST]
    if docs and without_docs:
        raise ValueError("Choose either --docs or --without-docs")
    selected = document_files if docs else files()
    if without_docs:
        selected = [f for f in selected if f not in document_files]
    if not selected:
        raise ValueError("No test files selected")
    return cmd + selected


def run(docs: bool, *, without_docs: bool = False) -> int:
    if not importlib.util.find_spec("pytest"):
        print('pytest is not installed: python3 -m pip install -e ".[test]" pytest-xdist', file=sys.stderr)
        return 1
    if not importlib.util.find_spec("xdist"):
        print("pytest-xdist is not installed: one process, a few minutes instead of one (python3 -m pip install pytest-xdist)", file=sys.stderr)
    return subprocess.run(command(docs, without_docs=without_docs), cwd=ROOT).returncode


if __name__ == "__main__":
    if "--run" in sys.argv[1:]:
        sys.exit(run("--docs" in sys.argv[1:], without_docs="--without-docs" in sys.argv[1:]))
    print("\n".join(files()))
