"""tools/ci_quick_tests.py: the quick round holds only files that need no Rust build and are not slow, and test.yml runs it and still runs every test in the shards."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import ci_pytest_aree as aree  # noqa: E402
import ci_quick_tests as q  # noqa: E402

WORKFLOW = (ROOT / ".github/workflows/test.yml").read_text(encoding="utf-8")


def job(name: str) -> str:
    """The text of one job of test.yml (from its key to the next job key)."""
    m = re.search(rf"^  {re.escape(name)}:\n(.*?)(?=^  [\w-]+:\n|\Z)", WORKFLOW, re.M | re.S)
    assert m, f"test.yml has no job {name}"
    return m.group(1)


def test_quick_files_exist_call_no_cargo_and_are_not_slow():
    files = q.files()
    slow = q.listed("pytest_lenti.txt") | q.listed("pytest_solo_311.txt")
    assert len(files) > 100, "the quick round lost most of its files"
    for f in files:
        assert (ROOT / f).is_file(), f
        assert not aree.calls_cargo(ROOT / f), f"{f} calls cargo"
        assert f not in slow, f"{f} is on a slow list"


def test_the_caps_that_fail_most_are_in_the_quick_round():
    files = q.files()
    for f in ("tests/test_peso_avvio.py", "tests/test_guardie_regole.py", "tests/test_tooltip_inventario.py"):
        assert f in files, f


def test_a_slow_list_names_files_without_the_test_suffix():
    assert all(f.endswith(".py") for f in q.listed("pytest_solo_311.txt"))
    assert "tests/test_feat_wasm.py" in q.listed("pytest_solo_311.txt")


def test_the_command_runs_the_listed_files():
    cmd = q.command()
    assert cmd[1:3] == ["-m", "pytest"] and cmd[-len(q.files()):] == q.files()


def test_the_workflow_runs_the_round_and_stops_only_a_pull_request():
    quick = job("quick")
    assert "tools/ci_quick_tests.py --run" in quick
    # the token that can cancel a run never reaches the code under test
    assert "persist-credentials: false" in quick and "actions: write" in quick
    stop = quick[quick.index('gh run cancel "$GITHUB_RUN_ID"') - 600:]
    assert "github.event_name == 'pull_request'" in stop and "steps.tests.conclusion == 'failure'" in stop
    # main is never cancelled (its caches are saved at the end of the run)
    assert WORKFLOW.count('gh run cancel "$GITHUB_RUN_ID"') == 2 and 'gh run cancel "$GITHUB_RUN_ID"' in job("javascript")


def test_the_shards_take_nothing_out_for_the_quick_round():
    assert "ci_quick_tests" not in job("pytest-shard")


def test_document_tests_have_one_required_owner():
    import yaml

    jobs = yaml.safe_load(WORKFLOW)["jobs"]
    shard = jobs["pytest-shard"]
    assert "rest-a" in [entry["parte"] for entry in shard["strategy"]["matrix"]["include"]]
    assert jobs["pytest"]["needs"] == "pytest-shard"
    steps = {step.get("name"): step for step in shard["steps"]}
    assert steps["Unit tests (documents only)"]["if"] == "steps.solo.outputs.solo == 'true' && matrix.parte == 'rest-a'"
    assert steps["Install"]["if"] == "steps.solo.outputs.solo != 'true' || matrix.parte == 'rest-a'"
    assert "tools/ci_solo_doc.py --pytest" in steps["Unit tests (documents only)"]["run"]
    assert "steps.solo.outputs.solo == 'true' && '--without-docs'" in job("quick")


def test_document_split_preserves_all_quick_files_without_overlap():
    def paths(cmd):
        return {arg for arg in cmd if arg.startswith("tests/")}

    docs = paths(q.command(docs=True))
    quick = paths(q.command())
    remaining = paths(q.command(without_docs=True))
    assert docs and remaining and docs.isdisjoint(remaining)
    assert remaining | docs == quick | docs
