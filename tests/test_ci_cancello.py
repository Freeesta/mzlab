"""tools/ci_cancello.py: the deploy step of pages.yml publishes unless a newer pages run on main has already published a newer site."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import ci_cancello as g  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]


def _pr(i, conclusion=None):
    return {"id": i, "conclusion": conclusion, "status": "completed" if conclusion else "in_progress"}


def test_deploy_is_skipped_only_when_a_newer_pages_run_has_already_published():
    assert g.superseded(10, [_pr(11, "success"), _pr(10, "success")]) == "11"
    assert g.superseded(10, [_pr(12, "success")]) == "12"


def test_a_newer_run_still_queued_or_running_does_not_starve_the_deploy():
    """10 Dec 2026: every run saw a newer one in progress and skipped its deploy, so the site stayed on the 08:51 build for hours."""
    assert g.superseded(10, [_pr(12), _pr(11)]) is None


def test_deploy_proceeds_when_no_newer_pages_run_exists():
    """A docs-only commit after this one starts no pages run: this commit must still publish."""
    assert g.superseded(10, [_pr(10, "success"), _pr(9, "success")]) is None
    assert g.superseded(10, []) is None


def test_a_newer_run_that_failed_or_was_cancelled_does_not_take_the_deploy():
    assert g.superseded(10, [_pr(13, "failure"), _pr(12, "cancelled"), _pr(11, "skipped")]) is None


def test_deploy_decision_output_and_api_error_means_deploy():
    assert g.deploy_decision(10, lambda: [_pr(11, "success")]) == "stale=true"
    assert g.deploy_decision(10, lambda: [_pr(11)]) == "stale=false"
    assert g.deploy_decision(10, lambda: [_pr(9, "success")]) == "stale=false"

    def boom():
        raise OSError("down")
    assert g.deploy_decision(10, boom) == "stale=false"


def test_the_deploy_job_publishes_only_when_not_superseded():
    text = (ROOT / ".github" / "workflows" / "pages.yml").read_text(encoding="utf-8")
    deploy = text[text.index("\n  deploy:"):]
    assert "ci_cancello.py --deploy-decision" in deploy and "actions: read" in deploy
    assert "steps.newer.outputs.stale != 'true'" in deploy.split("id: deployment")[1].split("uses:")[0]
