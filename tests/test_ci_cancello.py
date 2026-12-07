"""tools/ci_cancello.py: the deploy gate opens only when the required checks of every workflow succeeded on the commit, and closes at the first one that did not."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import ci_cancello as g  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
IDS = {"test.yml": 1, "rust.yml": 2, "sito-rust.yml": 3}


def runs(*wfs):
    return [{"id": IDS[w], "path": f".github/workflows/{w}"} for w in wfs]


def jobs(status="completed", conclusion="success", over=None):
    """Every required job of each run in the same state, except the ones in `over` {name: (status, conclusion)}."""
    over = over or {}
    def f(run_id):
        wf = next(w for w, i in IDS.items() if i == run_id)
        return [{"name": n, "status": over.get(n, (status, conclusion))[0], "conclusion": over.get(n, (status, conclusion))[1]} for n in g.REQUIRED[wf]]
    return f


def none(_sha, _wf):
    return []


def run(seq_runs, seq_jobs, timeout=1e9, direct=none):
    r, j = iter(seq_runs), iter(seq_jobs)
    slept = []
    state = {}
    def runs_f(_sha):
        state["jobs"] = next(j)
        return next(r)
    code = g.wait("a" * 40, runs=runs_f, jobs=lambda i: state["jobs"](i), sleep=slept.append, timeout=timeout, direct=direct)
    return code, len(slept)


def test_opens_when_every_required_check_is_green():
    allwf = runs(*IDS)
    code, polls = run([runs("test.yml"), allwf, allwf], [jobs(), jobs("in_progress", None), jobs()])
    assert (code, polls) == (0, 2)


def test_closes_at_the_first_red_check_without_waiting_for_the_others():
    code, polls = run([runs(*IDS)], [jobs("in_progress", None, over={"rust-ok": ("completed", "failure")})])
    assert (code, polls) == (1, 0)


def test_a_cancelled_or_skipped_summary_job_is_not_green():
    for c in ("cancelled", "skipped"):
        v, _ = g.check("x", lambda _s: runs(*IDS), jobs(over={"sito": ("completed", c)}), none)
        assert v.startswith("sito-rust.yml fail")


def test_a_workflow_that_never_starts_closes_the_gate():
    n = g.MISSING_POLLS
    code, polls = run([runs("test.yml", "rust.yml")] * n, [jobs()] * n)
    assert (code, polls) == (1, n - 1)


def test_a_run_the_listing_omits_but_the_direct_query_returns_opens_the_gate():
    """The failure of commit 2bad043d: test.yml had a green push run that the listing did not show."""
    def direct(_sha, wf):
        return [{"id": IDS[wf], "path": f".github/workflows/{wf}", "head_sha": "a" * 40}]
    code, polls = run([runs("rust.yml", "sito-rust.yml")] * 3, [jobs()] * 3, direct=direct)
    assert (code, polls) == (0, 0)


def test_a_run_from_another_commit_in_the_direct_query_is_ignored():
    def direct(_sha, wf):
        return [{"id": IDS[wf], "path": wf, "head_sha": "b" * 40}]
    v, missing = g.check("a" * 40, lambda _s: runs("rust.yml", "sito-rust.yml"), jobs(), direct)
    assert v is None and missing == ["test.yml"]


def test_a_run_that_appears_after_15_polls_still_opens_the_gate(capsys):
    """MISSING_POLLS counts polls in a row: a workflow late by 15 polls closes the gate only if the count says so."""
    n = 15
    seq = [runs("rust.yml", "sito-rust.yml")] * n + [runs(*IDS)]
    code, polls = run(seq, [jobs()] * len(seq))
    out = capsys.readouterr().out
    assert (code, polls) == (1, g.MISSING_POLLS - 1) and "no push run on this commit: test.yml" in out
    # the same appearance within the allowance opens it
    seq = [runs("rust.yml", "sito-rust.yml")] * (g.MISSING_POLLS - 1) + [runs(*IDS)]
    assert run(seq, [jobs()] * len(seq)) == (0, g.MISSING_POLLS - 1)


def test_a_workflow_truly_absent_closes_with_the_polls_in_a_row_message(capsys):
    n = g.MISSING_POLLS
    code, _ = run([runs("rust.yml", "sito-rust.yml")] * n, [jobs()] * n)
    out = capsys.readouterr().out
    assert code == 1 and f"for {n} polls in a row" in out and "test.yml: not listed (2 runs returned)" in out


def test_an_api_error_in_the_direct_query_does_not_open_the_gate():
    def boom(_sha, _wf):
        raise OSError("down")
    code, _ = run([runs("rust.yml", "sito-rust.yml")], [jobs()], timeout=-1, direct=boom)
    assert code == 1  # retried until the timeout closes it, never "ok"


def test_the_newest_run_of_a_workflow_counts():
    old = {"id": 1, "path": ".github/workflows/test.yml"}
    new = {"id": 9, "path": ".github/workflows/test.yml@refs/heads/main"}
    assert g.newest([new, old, {"id": 5, "path": ".github/workflows/notte.yml"}]) == {"test.yml": new}


def test_still_running_at_the_timeout_closes_the_gate():
    code, _ = run([runs(*IDS)] * 3, [jobs("in_progress", None)] * 3, timeout=-1)
    assert code == 1


def test_required_names_exist_in_their_workflows():
    """A renamed summary job would close the gate on every push: each name is the `name:` (or the key) of a job of its workflow."""
    for wf, names in g.REQUIRED.items():
        text = (ROOT / ".github" / "workflows" / wf).read_text(encoding="utf-8")
        for n in names:
            base = n.split(" (")[0]
            assert f"\n  {base}:\n" in text or f"name: {base} (" in text or f"name: {n}\n" in text, (wf, n)


def test_every_required_workflow_runs_on_push_to_main():
    for wf in g.REQUIRED:
        text = (ROOT / ".github" / "workflows" / wf).read_text(encoding="utf-8")
        on = text[text.index("\non:"):text.index("\npermissions:")]
        assert "  push:\n    branches: [main]\n" in on and "paths" not in on.split("  push:")[1].split("\n  pull_request")[0], wf


def _pr(i, conclusion=None):
    return {"id": i, "conclusion": conclusion, "status": "completed" if conclusion else "in_progress"}


def test_deploy_is_skipped_only_when_a_newer_pages_run_will_publish():
    assert g.superseded(10, [_pr(11), _pr(10, "success")]) == "11"
    assert g.superseded(10, [_pr(12, "success")]) == "12"


def test_deploy_proceeds_when_no_newer_pages_run_exists():
    """A docs-only commit after this one starts no pages run: this commit must still publish."""
    assert g.superseded(10, [_pr(10, "success"), _pr(9, "success")]) is None
    assert g.superseded(10, []) is None


def test_a_newer_run_that_failed_or_was_cancelled_does_not_take_the_deploy():
    assert g.superseded(10, [_pr(13, "failure"), _pr(12, "cancelled"), _pr(11, "skipped")]) is None


def test_deploy_decision_output_and_api_error_means_deploy():
    assert g.deploy_decision(10, lambda: [_pr(11)]) == "stale=true"
    assert g.deploy_decision(10, lambda: [_pr(9, "success")]) == "stale=false"

    def boom():
        raise OSError("down")
    assert g.deploy_decision(10, boom) == "stale=false"


def test_the_deploy_job_publishes_only_when_not_superseded():
    text = (ROOT / ".github" / "workflows" / "pages.yml").read_text(encoding="utf-8")
    deploy = text[text.index("\n  deploy:"):]
    assert "ci_cancello.py --deploy-decision" in deploy and "actions: read" in deploy
    assert "steps.newer.outputs.stale != 'true'" in deploy.split("id: deployment")[1].split("uses:")[0]


def test_a_run_replaced_by_a_newer_commit_is_judged_by_the_newest_run():
    """test, rust and sito-rust of main keep one waiting run: an older commit ends cancelled and the run that replaced it stands for it."""
    old = [{"id": i, "path": f".github/workflows/{w}", "conclusion": "cancelled"} for w, i in IDS.items()]
    newest = {w: {"id": i + 10, "path": f".github/workflows/{w}", "head_sha": "b" * 40} for w, i in IDS.items()}
    IDS.update({w: r["id"] for w, r in newest.items()})
    try:
        def j(run_id):
            wf = next(w for w, i in IDS.items() if i == run_id)
            return [{"name": n, "status": "completed", "conclusion": "success"} for n in g.REQUIRED[wf]]
        v, _ = g.check("a" * 40, lambda _s: old, j, none, lambda wf, _id: newest[wf])
        assert v == "ok"
    finally:
        IDS.update({"test.yml": 1, "rust.yml": 2, "sito-rust.yml": 3})


def test_a_cancelled_run_with_no_newer_run_keeps_the_gate_closed():
    cancelled = [{"id": i, "path": f".github/workflows/{w}", "conclusion": "cancelled"} for w, i in IDS.items()]
    v, _ = g.check("a" * 40, lambda _s: cancelled, jobs(status="completed", conclusion="cancelled"), none, lambda _wf, _id: None)
    assert v and v.startswith("test.yml fail")
