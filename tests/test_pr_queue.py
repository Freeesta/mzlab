"""Reservation conflicts and the compact queue report use synthetic paths."""
import pytest
from tools import pr_queue as q


def test_claims_are_atomic_across_connections_and_expire(tmp_path):
    path = tmp_path / "claims.db"
    a, b = q.database(path), q.database(path)
    jobs = {"reader": ["src/raw"], "parser": ["src"], "other": ["other", "src/raw2"], "extra": ["extra"]}
    result = q.dispatch(a, jobs, ["A", "B"], {}, 1, 1)
    assert result["assigned"]["A"]["task"] == "reader"
    assert result["assigned"]["B"]["task"] == "other"
    assert "reader" in result["waiting"]["parser"][0]
    assert result["waiting"]["extra"] == ["no free worker"]
    for p in ("src", "src/raw", "src/raw/file"):
        assert q.dispatch(b, {"next": [p]}, ["C"], {}, 2, 1)["waiting"]
    assert q.dispatch(b, {"reader": ["different"]}, ["C"], {}, 2, 1)["waiting"]
    assert q.dispatch(b, {"parser": ["src/raw/file"]}, ["C"], {}, 3601, 1)["assigned"]
    assert q.dispatch(a, {"ui": ["styles"]}, ["A"], {4: {"styles/x"}}, 3602, 1)["waiting"]


def test_open_files_include_renames(monkeypatch):
    def pages(url):
        if "files?" in url:
            return [{"filename": "b", "previous_filename": "a"}]
        return [{"number": 42}]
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
