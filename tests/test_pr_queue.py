"""Reservation conflicts and the compact queue report use synthetic paths."""
import pytest
from tools import pr_queue as q


def test_claims_are_atomic_across_connections_and_expire(tmp_path):
    path = tmp_path / "claims.db"
    a, b = q.database(path), q.database(path)
    jobs = {"reader": ["src/raw"], "parser": ["src"], "other": ["other", "src/raw2"], "extra": ["extra"]}
    result = q.dispatch(a, jobs, ["A", "B"], {}, 1, clock=lambda: 1)
    assert result["assigned"]["A"]["task"] == "reader"
    assert result["assigned"]["B"]["task"] == "other"
    assert "reader" in result["waiting"]["parser"][0]
    assert result["waiting"]["extra"] == ["no free worker"]
    for p in ("src", "src/raw", "src/raw/file"):
        assert q.dispatch(b, {"next": [p]}, ["C"], {}, 1, clock=lambda: 2)["waiting"]
    assert q.dispatch(b, {"reader": ["different"]}, ["C"], {}, 1, clock=lambda: 2)["waiting"]
    assert q.dispatch(b, {"parser": ["src/raw/file"]}, ["C"], {}, 1, clock=lambda: 3601)["assigned"]
    assert q.dispatch(a, {"ui": ["styles"]}, ["A"], {4: {"styles/x"}}, 1, clock=lambda: 3602)["waiting"]


def test_open_files_include_renames(monkeypatch):
    def pages(url):
        if "files?" in url:
            return [{"filename": "b", "previous_filename": "a"}]
        assert "base=" not in url
        return [{"number": 42, "base": {"ref": "feature"}}]
    monkeypatch.setattr(q, "pages", pages)
    assert q.open_files() == {42: {"a", "b"}}


def test_incomplete_files_fail_closed(monkeypatch):
    monkeypatch.setattr(q, "pages", lambda url: [] if "files?" in url else [{"number": 1}])
    with pytest.raises(SystemExit, match="incomplete"):
        q.open_files()


def test_overlap_report(capsys):
    q.report({4: {"a", "b"}, 2: {"a"}, 3: {"b"}, 5: {"z"}})
    out = capsys.readouterr().out
    assert out.count("shared") == 2
    assert out.endswith("#4(2) #2(1) #3(1) #5(0)\n")


def test_reserved_path_cannot_escape_repo(monkeypatch, tmp_path):
    monkeypatch.setattr("sys.argv", ["pr_queue.py", "--db", str(tmp_path / "q"), "claim", "a", "../other"])
    with pytest.raises(SystemExit):
        q.main()


def test_renew_is_atomic_and_never_revives_or_shortens_a_claim(tmp_path, monkeypatch):
    db = q.database(tmp_path / "q")
    q.dispatch(db, {"task": ["a"]}, ["worker"], {}, 1, clock=lambda: 0)
    monkeypatch.setattr(q.time, "time", lambda: 10)
    with pytest.raises(SystemExit, match="overlap"):
        q.renew(db, "task", {1: {"a/file"}}, 3)
    assert db.execute("SELECT expires FROM claims").fetchone() == (3600,)
    q.renew(db, "task", {}, 3)
    q.renew(db, "task", {}, 1)
    assert db.execute("SELECT expires FROM claims").fetchone() == (10810,)
    monkeypatch.setattr(q.time, "time", lambda: 10810)
    with pytest.raises(SystemExit, match="expired"):
        q.renew(db, "task", {}, 1)


def test_worker_assignments_survive_reopening(tmp_path):
    path = tmp_path / "claims"
    db = q.database(path)
    q.dispatch(db, {"task": ["a"]}, ["A"], {}, 1, clock=lambda: 1)
    db.close()
    with q.database(path) as other:
        assert other.execute("SELECT task,worker FROM claims").fetchall() == [("task", "A")]
        result = q.dispatch(other, {"second": ["b"]}, ["A", "B"], {}, 1, clock=lambda: 2)
        assert list(result["assigned"]) == ["B"]


def test_hold_on_partial_overlap_keeps_uncovered_path_reserved(tmp_path, monkeypatch, capsys):
    db = q.database(tmp_path / "q")
    q.dispatch(db, {"task": ["a", "b"]}, ["worker"], {}, 1, clock=lambda: 0)
    monkeypatch.setattr(q.time, "time", lambda: 10)
    q.renew(db, "task", {1: {"a/file"}}, 3, hold_on_overlap=True)
    assert "overlap" in capsys.readouterr().err
    result = q.dispatch(db, {"other": ["b"]}, ["other"], {}, 1, clock=lambda: 3601)
    assert "other" in result["waiting"]
    monkeypatch.setattr(q.time, "time", lambda: 10810)
    with pytest.raises(SystemExit, match="expired"):
        q.renew(db, "task", {}, 3, hold_on_overlap=True)


def test_lease_starts_inside_the_transaction(tmp_path):
    db = q.database(tmp_path / "claims")

    def clock():
        assert db.in_transaction
        return 4000

    q.dispatch(db, {"task": ["a"]}, ["worker"], {}, 1, clock=clock)
    assert db.execute("SELECT expires FROM claims").fetchone() == (7600,)


@pytest.mark.parametrize("invalid", ["", "  ", " A", "A ", None, 42])
def test_bad_worker_rejects_whole_batch(tmp_path, invalid):
    db = q.database(tmp_path / "claims.db")
    with pytest.raises(SystemExit, match="Worker IDs"):
        q.dispatch(db, {"task": ["a"]}, ["A", invalid], {}, 1)
    assert db.execute("SELECT COUNT(*) FROM claims").fetchone() == (0,)
