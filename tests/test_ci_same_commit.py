"""tools/ci_same_commit.py: a nightly job reuses the push run of its commit only when that run's job is green (and its artifact kept); any doubt does the work."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import ci_same_commit as s  # noqa: E402

SHA = "a" * 40


def fake(runs, jobs, artifacts=None):
    """An API answering from dicts: runs [(id, sha)], jobs {id: [(name, conclusion)]}, artifacts {id: [(name, expired)]}."""
    def get(path):
        if path.startswith("actions/workflows/"):
            return {"workflow_runs": [{"id": i, "head_sha": h} for i, h in runs]}
        rid = int(path.split("/")[2])
        if "/jobs" in path:
            return {"jobs": [{"name": n, "conclusion": c} for n, c in jobs.get(rid, [])]}
        return {"artifacts": [{"name": n, "expired": e} for n, e in (artifacts or {}).get(rid, [])]}
    return get


def test_green_job_with_kept_artifact_is_reused():
    get = fake([(7, SHA)], {7: [("sito-wasm-core", "success")]}, {7: [("wasm-core", False)]})
    assert s.artifact_run("sito-rust.yml", "sito-wasm-core", "wasm-core", SHA, get) == 7


def test_expired_artifact_builds():
    get = fake([(7, SHA)], {7: [("sito-wasm-core", "success")]}, {7: [("wasm-core", True)]})
    assert s.artifact_run("sito-rust.yml", "sito-wasm-core", "wasm-core", SHA, get) is None


def test_skipped_or_red_job_builds():
    for c in ("skipped", "failure", "cancelled"):
        get = fake([(7, SHA)], {7: [("sito-wasm-core", c)]}, {7: [("wasm-core", False)]})
        assert s.artifact_run("sito-rust.yml", "sito-wasm-core", "wasm-core", SHA, get) is None


def test_other_commit_is_ignored():
    get = fake([(7, "b" * 40)], {7: [("sito-e2e", "success")]})
    assert not s.done("sito-rust.yml", "sito-e2e", SHA, get)


def test_done_needs_the_named_job_green():
    assert s.done("sito-rust.yml", "sito-e2e", SHA, fake([(7, SHA)], {7: [("sito-e2e", "success")]}))
    assert not s.done("sito-rust.yml", "sito-e2e", SHA, fake([(7, SHA)], {7: [("sito-e2e", "skipped"), ("sito", "success")]}))


def test_api_failure_does_the_work():
    def broken(_path):
        raise OSError("network")
    assert s.artifact_run("sito-rust.yml", "sito-wasm-core", "wasm-core", SHA, broken) is None
    assert not s.done("sito-rust.yml", "sito-e2e", SHA, broken)


def test_main_writes_only_on_reuse(tmp_path, monkeypatch):
    out = tmp_path / "out"
    monkeypatch.setenv("GITHUB_OUTPUT", str(out))
    monkeypatch.setattr(s, "api", fake([(9, SHA)], {9: [("sito-e2e", "success")]}))
    assert s.main(["x", "done", "sito-rust.yml", "sito-e2e", SHA]) == 0
    assert out.read_text() == "done=true\n"
    monkeypatch.setattr(s, "api", fake([], {}))
    out.write_text("")
    assert s.main(["x", "done", "sito-rust.yml", "sito-e2e", SHA]) == 0
    assert out.read_text() == ""
    assert s.main(["x", "nope"]) == 2
