"""The coordinator only acts on named and reviewed commits."""
import pytest
from tools import agent_merge as m

SHA = "a" * 40


def ready():
    checks = {"pageInfo": {"hasNextPage": False}, "nodes": [{"name": "CodeRabbit", "conclusion": "SUCCESS", "checkSuite": {"app": {"databaseId": 347564}}}]}
    commit = {"oid": SHA, "statusCheckRollup": {"contexts": checks}}
    return dict(state="OPEN", headRefOid=SHA, baseRefName="main", isDraft=False, headRepository={"nameWithOwner": m.REPO},
                mergeable="MERGEABLE", mergeStateStatus="BLOCKED", autoMergeRequest=None, reviewDecision=None,
                reviewThreads={"nodes": [], "pageInfo": {"hasNextPage": False}}, commits={"nodes": [{"commit": commit}]})


@pytest.mark.parametrize("change", [dict(isDraft=True), dict(headRefOid="b" * 40), dict(baseRefName="other"),
                                    dict(mergeStateStatus="BEHIND"), dict(headRepository=None), dict(mergeable="UNKNOWN"), dict(reviewDecision="CHANGES_REQUESTED"),
                                    dict(autoMergeRequest={"enabledAt": "today"}), dict(state="CLOSED")])
def test_stop(change):
    assert m.decision({**ready(), **change}, SHA) != "admit"


def test_incomplete_or_red_checks_and_threads():
    p = ready()
    checks = p["commits"]["nodes"][0]["commit"]["statusCheckRollup"]["contexts"]
    for state in ("PENDING", "FAILURE", "SKIPPED"):
        checks["nodes"][0]["conclusion"] = state
        assert m.decision(p, SHA) != "admit"
    checks["nodes"][0]["conclusion"] = "SUCCESS"
    checks["nodes"].append({"name": "tests", "conclusion": "FAILURE"})
    assert m.decision(p, SHA) != "admit"
    checks["nodes"].pop()
    checks["pageInfo"]["hasNextPage"] = True
    assert m.decision(p, SHA) != "admit"
    p = ready()
    p["reviewThreads"]["nodes"].append({"isResolved": False})
    assert m.decision(p, SHA) != "admit"


def test_explicit_order_dry_run_and_single_admission(monkeypatch):
    calls = []
    monkeypatch.setattr(m, "read", lambda n: dict(ready(), state="MERGED" if n == 1 else "OPEN"))
    monkeypatch.setattr(m.subprocess, "run", lambda cmd, check: calls.append(cmd))
    entries = [(1, SHA), (2, SHA), (3, SHA)]
    m.advance(entries, False)
    assert not calls
    m.advance(entries, True)
    assert calls == [["gh", "pr", "merge", "2", "--repo", m.REPO, "--auto", "--squash", "--match-head-commit", SHA]]
    m.advance([(1, "b" * 40), (2, SHA)], True)
    assert len(calls) == 1


def test_status_name_alone_does_not_identify_the_review_app():
    p = ready()
    checks = p["commits"]["nodes"][0]["commit"]["statusCheckRollup"]["contexts"]
    checks["nodes"] = [{"context": "CodeRabbit", "state": "SUCCESS"}]
    assert m.decision(p, SHA) != "admit"
