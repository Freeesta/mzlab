"""tools/fondi_main.py in a temporary repository: a conflict on a generated JSON resolves itself, one on a .rs file stops."""
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import fondi_main as f  # noqa: E402


def sh(cwd, *a):
    return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *a], cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def write(repo, name, testo, msg):
    (Path(repo) / name).write_text(testo)
    sh(repo, "add", "-A")
    sh(repo, "commit", "-qm", msg)


def prepare(tmp_path, file):
    origin, clone = tmp_path / "o.git", tmp_path / "c"
    sh(tmp_path, "init", "-q", "--bare", "-b", "main", str(origin))
    sh(tmp_path, "clone", "-q", str(origin), str(clone))
    write(clone, file, "base\n", "base")
    sh(clone, "push", "-q", "origin", "HEAD:main")
    sh(clone, "checkout", "-q", "-b", "claude/x")
    write(clone, file, "branch\n", "branch")
    sh(clone, "checkout", "-q", "main")
    write(clone, file, "main\n", "main")
    sh(clone, "push", "-q", "origin", "HEAD:main")
    sh(clone, "checkout", "-q", "claude/x")
    return clone


def test_a_conflict_in_a_generated_file_resolves(tmp_path):
    clone = prepare(tmp_path, "gen.json")
    gen = {"gen.json": [sys.executable, "-c", "open('gen.json','w').write('regenerated\\n')"]}
    rows = []
    assert f.fondi(clone, gen, rows.append) == 0
    assert (clone / "gen.json").read_text() == "regenerated\n"
    assert sh(clone, "status", "--porcelain") == "" and len(sh(clone, "log", "--merges", "--format=%h").split()) == 1


def test_human_stops(tmp_path):
    clone = prepare(tmp_path, "motore.rs")
    rows = []
    assert f.fondi(clone, {"gen.json": ["true"]}, rows.append) == 1
    assert "  motore.rs" in rows
    assert "motore.rs" in sh(clone, "diff", "--name-only", "--diff-filter=U")


def prepare_clean(tmp_path):
    """main moved on a file the branch did not touch: behind, no conflict."""
    clone = prepare(tmp_path, "a.txt")
    sh(clone, "reset", "-q", "--hard", "HEAD~1")
    write(clone, "b.txt", "branch\n", "branch b")
    return clone


def test_no_conflict_refused(tmp_path):
    clone = prepare_clean(tmp_path)
    head, rows = sh(clone, "rev-parse", "HEAD"), []
    assert f.fondi(clone, {}, rows.append) == 3
    assert sh(clone, "rev-parse", "HEAD") == head and sh(clone, "status", "--porcelain") == ""
    assert any(r.startswith("refused") for r in rows)


def test_no_conflict_force_merges(tmp_path):
    clone = prepare_clean(tmp_path)
    assert f.fondi(clone, {}, [].append, force=True) == 0
    assert len(sh(clone, "log", "--merges", "--format=%h").split()) == 1


def test_up_to_date_nothing(tmp_path):
    clone = prepare_clean(tmp_path)
    f.fondi(clone, {}, [].append, force=True)
    head = sh(clone, "rev-parse", "HEAD")
    assert f.fondi(clone, {}, [].append) == 0 and sh(clone, "rev-parse", "HEAD") == head


def test_the_cli_reference_pages_are_regenerated_but_the_help_snapshot_is_merged_by_hand():
    from pathlib import Path
    assert "crates/mzlab-cli/tests/data/help/help_snapshot.txt" not in f.GENERATI   # it lists the invocations of the branch: main's copy would drop them
    pages = [k for k in f.GENERATI if k.startswith("docs/manual/cli/")]
    assert "docs/manual/cli/reference.md" in pages and "docs/manual/cli/ref-file.md" in pages
    assert {tuple(f.GENERATI[k]) for k in pages} == {(f.PY, "tools/manual_cli.py")}
    assert all((Path(f.ROOT) / k).is_file() for k in pages)


def test_a_generated_file_that_is_a_link_outside_the_checkout_is_never_written(tmp_path):
    clone = prepare(tmp_path, "gen.json")
    target = tmp_path / "elsewhere.txt"
    target.write_text("keep\n")
    (clone / "other.json").symlink_to(target)
    sh(clone, "add", "other.json")
    sh(clone, "commit", "-qm", "link")
    gen = {"gen.json": [sys.executable, "-c", "open('other.json','w').write('hacked\\n')"], "other.json": ["true"]}
    rows = []
    assert f.fondi(clone, gen, rows.append) == 1
    assert target.read_text() == "keep\n" and any("other.json" in r for r in rows)
    assert "gen.json" in sh(clone, "diff", "--name-only", "--diff-filter=U")


def test_a_generated_page_deleted_on_main_stops_before_any_file_changes(tmp_path):
    origin, clone = tmp_path / "o.git", tmp_path / "c"
    sh(tmp_path, "init", "-q", "--bare", "-b", "main", str(origin))
    sh(tmp_path, "clone", "-q", str(origin), str(clone))
    write(clone, "gen.json", "base\n", "base")
    sh(clone, "push", "-q", "origin", "HEAD:main")
    sh(clone, "checkout", "-q", "-b", "claude/x")
    write(clone, "gen.json", "branch\n", "branch")
    sh(clone, "checkout", "-q", "main")
    sh(clone, "rm", "-q", "gen.json")
    sh(clone, "commit", "-qm", "main removes it")
    sh(clone, "push", "-q", "origin", "HEAD:main")
    sh(clone, "checkout", "-q", "claude/x")
    rows = []
    assert f.fondi(clone, {"gen.json": ["true"]}, rows.append) == 1
    assert any("deleted on main" in r for r in rows)
    assert "gen.json" in sh(clone, "diff", "--name-only", "--diff-filter=U")


def test_local_edits_to_a_generated_file_stop_the_merge_before_anything_happens(tmp_path):
    clone = prepare(tmp_path, "gen.json")
    (clone / "other.json").write_text("mine\n")
    sh(clone, "add", "other.json")
    sh(clone, "commit", "-qm", "other")
    (clone / "other.json").write_text("local draft\n")
    gen = {"gen.json": ["true"], "other.json": ["true"]}
    rows = []
    assert f.fondi(clone, gen, rows.append) == 1
    assert (clone / "other.json").read_text() == "local draft\n" and any("other.json" in r for r in rows)
    assert not sh(clone, "diff", "--name-only", "--diff-filter=U")


def test_all_generated_files_are_staged_after_regeneration(tmp_path):
    clone = prepare(tmp_path, "gen.json")
    write(clone, "other.json", "one\n", "other")
    gen = {"gen.json": [sys.executable, "-c", "open('gen.json','w').write('x\\n');open('other.json','w').write('two\\n')"], "other.json": ["true"]}
    assert f.fondi(clone, gen, [].append) == 0
    assert sh(clone, "status", "--porcelain") == "" and (clone / "other.json").read_text() == "two\n"


def test_a_mixed_conflict_resumes_after_the_human_file_is_resolved(tmp_path):
    origin, clone = tmp_path / "o.git", tmp_path / "c"
    sh(tmp_path, "init", "-q", "--bare", "-b", "main", str(origin))
    sh(tmp_path, "clone", "-q", str(origin), str(clone))
    for n in ("gen.json", "h.txt"):
        write(clone, n, "base\n", "base " + n)
    sh(clone, "push", "-q", "origin", "HEAD:main")
    sh(clone, "checkout", "-q", "-b", "claude/x")
    write(clone, "gen.json", "branch\n", "branch gen")
    write(clone, "h.txt", "branch\n", "branch h")
    sh(clone, "checkout", "-q", "main")
    write(clone, "gen.json", "main\n", "main gen")
    write(clone, "h.txt", "main\n", "main h")
    sh(clone, "push", "-q", "origin", "HEAD:main")
    sh(clone, "checkout", "-q", "claude/x")
    gen = {"gen.json": [sys.executable, "-c", "open('gen.json','w').write('regenerated\\n')"]}
    assert f.fondi(clone, gen, [].append) == 1
    (clone / "h.txt").write_text("both\n")
    sh(clone, "add", "h.txt")
    assert f.fondi(clone, gen, [].append) == 0
    assert (clone / "gen.json").read_text() == "regenerated\n" and (clone / "h.txt").read_text() == "both\n"
    assert sh(clone, "status", "--porcelain") == ""


def test_an_ignored_generated_file_is_never_staged(tmp_path):
    clone = prepare(tmp_path, "gen.json")
    (clone / ".gitignore").write_text("map.md\n")
    sh(clone, "add", ".gitignore")
    sh(clone, "commit", "-qm", "ignore")
    (clone / "map.md").write_text("local\n")
    gen = {"gen.json": [sys.executable, "-c", "open('gen.json','w').write('x\\n')"], "map.md": ["true"]}
    assert f.fondi(clone, gen, [].append) == 0
    assert (clone / "map.md").read_text() == "local\n" and "map.md" not in sh(clone, "ls-files")
