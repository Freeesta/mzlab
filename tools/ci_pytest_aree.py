"""Which pytest files a pull request needs: the tests that call cargo (the slow ones: they build or install Rust and .wasm) are left out when the diff cannot reach them.
`python3 tools/ci_pytest_aree.py <base sha>` writes `ignore=--ignore=tests/a.py ...` (what to leave out) and `cargo=true|false` (is any cargo test left) to $GITHUB_OUTPUT; `--build <base sha>` writes `solo=true` when no test that calls
cargo is selected, so the `prebuilt` jobs have nothing to build. Only a `pull_request` is reduced: push, merge_group, no base or a git failure keep every test.
The table is derived from the sources, so it cannot go stale: a test calls cargo when it (or a tests/ or tools/ module it imports) names cargo_util, build_example, the prebuilt helpers or
"cargo" as a string (a command); it depends on RUST_INPUTS, on the files the crates embed (include_str!/include_bytes!) and on the area of every path-like word its source or its helpers (node scripts, imported modules) mention (AREAS). A new test therefore
selects itself by default. A test whose cargo calls all name their packages literally (`-p X`, `example("X", ...)`, the cli helpers) counts a file
under crates/ only when that crate is in the dependency closure of its packages (path dependencies of every table of the manifests), and an
embedded file only when one of those crates embeds it; a non-literal call keeps every Rust input. `--build BASE --group NAME` (a prebuilt job)
writes `solo=true` also when no selected test builds a package of that group of tools/ci_prebuilt.py. The native sources of the desktop app (DESKTOP_NATIVE: no crate depends on it) select only the tests whose sources name the app or walk the crates. Any changed file outside KNOWN and RUST_INPUTS (workflows, the Python package, tools/ ...) or any non-test file under tests/ selects everything; a changed test selects itself."""
import ast
import os
import re
import subprocess
import sys
import tomllib
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# what a Rust build reads besides the files the crates embed: the crates, lockfile, toolchain, vendored sources and cargo config
RUST_INPUTS = [re.compile(p) for p in (r"crates/", r"Cargo\.(toml|lock)$", r"rust-toolchain\.toml$", r"vendor/", r"\.cargo/")]
# path-like word in a test source -> the changed files that can alter that test (a test that never names an area is independent of it)
AREAS = {
    r"mzlab/web|[\"']web[\"']|\bWEB\b|build_site|prepara_sito|\bsite/|esempi": re.compile(r"mzlab/web/"),
    r"TP_Mine": re.compile(r"TP_Mine/"),
    r"\bdocs/|[\"']docs[\"']": re.compile(r"docs/"),
    r"tests_e2e": re.compile(r"tests_e2e/"),
    r"\.claude": re.compile(r"\.claude/"),
    r"\.md\b|CLAUDE|CHANGELOG": re.compile(r".*\.md$"),
}
# areas that, changed alone, reduce the selection (everything else selects all)
KNOWN = [re.compile(p) for p in (r"mzlab/web/", r"TP_Mine/", r"docs/", r"tests_e2e/", r"\.claude/", r"[^/]+\.md$")]
# the app is a leaf of the workspace (tests/test_ci_inputs.py checks cargo's graph): these files change no other build, so only a test that names its crate, walks crates/ or builds the workspace reads them
DESKTOP_NATIVE = re.compile(r"crates/mzlab-desktop/((src|tests|examples|capabilities|icons)/|build\.rs$)")
DESKTOP_WORDS = re.compile(r"mzlab[-_]desktop|crates[\"']\s*\)?\s*\.(?:rglob|glob|iterdir)|crates/\*|[\"']crates[\"']|--workspace")
CARGO = re.compile(r"cargo_util|build_example|ci_prebuilt|MZLAB_PREBUILT|[\"']cargo[\"']|\bcu\.(build|cli|example|installed)\b")
EMBED = re.compile(r"include(?:_str|_bytes)?!\(\s*\"([^\"]+)\"")


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8", errors="replace") if path.is_file() else ""


def calls_cargo(path: Path, seen: frozenset = frozenset()) -> bool:
    """True when the file names cargo, or imports a local module (tests/ or tools/) that does."""
    text = read(path)
    if CARGO.search(text):
        return True
    for mod in re.findall(r"^\s*(?:from|import)\s+(\w+)", text, re.M):
        for d in ("tests", "tools"):
            dep = ROOT / d / f"{mod}.py"
            if dep.is_file() and dep != path and dep not in seen and calls_cargo(dep, seen | {path}):
                return True
    return False


@lru_cache(maxsize=None)
def helpers(path: Path) -> tuple[tuple[Path, str], ...]:
    """(path, text) of a test, of the node scripts it names (`tests/*_node.js|mjs`) and of the tests/ and tools/ modules it imports, transitively."""
    seen: set[Path] = set()
    todo = [path]
    out = []
    while todo:
        p = todo.pop()
        if p in seen:
            continue
        seen.add(p)
        text = read(p)
        out.append((p, text))
        names = set(re.findall(r"\b[\w-]+_node\.m?js\b", text)) | {f"{m}.py" for m in re.findall(r"^\s*(?:from|import)\s+(\w+)", text, re.M)}
        for d in (ROOT / "tests", ROOT / "tools"):
            for n in names:
                pkg = d / n[:-3] if n.endswith(".py") else None
                if pkg is not None and (pkg / "__init__.py").is_file():      # a package wins over a module of the same name (tools/bench/ over tools/bench.py)
                    todo += sorted(pkg.rglob("*.py"))
                elif (d / n).is_file():
                    todo.append(d / n)
    return tuple(out)


def helpers_text(path: Path) -> str:
    """The text of a test and of its helpers (`helpers`): the paths a helper loads count as the test's own."""
    return "\n".join(t for _, t in helpers(path))


def embedded(under: str = "crates") -> set[str]:
    """Files outside crates/ that a crate embeds at compile time (the repository-relative paths); `under` narrows the scan to one crate folder."""
    out = set()
    for rs in (ROOT / under).rglob("*.rs"):
        for rel in EMBED.findall(read(rs)):
            p = (rs.parent / rel).resolve()
            try:
                r = p.relative_to(ROOT).as_posix()
            except ValueError:
                continue
            if not r.startswith("crates/"):
                out.add(r)
    return out


@lru_cache(maxsize=1)
def workspace() -> dict[str, tuple[str, frozenset[str]]]:
    """package name -> (its folder under crates/, the names of the path packages it depends on: every dependency table, target ones included)."""
    out: dict[str, tuple[str, frozenset[str]]] = {}
    for toml in sorted((ROOT / "crates").glob("*/Cargo.toml")):
        d = tomllib.loads(read(toml))
        tables = [d.get(k, {}) for k in ("dependencies", "dev-dependencies", "build-dependencies")]
        tables += [t.get(k, {}) for t in d.get("target", {}).values() for k in ("dependencies", "dev-dependencies", "build-dependencies")]
        deps = {v.get("package", k) for t in tables for k, v in t.items() if isinstance(v, dict) and "path" in v}
        out[d["package"]["name"]] = (toml.parent.name, frozenset(deps))
    return out


def closure(packages: set[str]) -> set[str] | None:
    """The crate folders (under crates/) a build of these packages reads, or None when one is not a workspace package (then every Rust input counts)."""
    ws, dirs, todo = workspace(), set(), list(packages)
    while todo:
        p = todo.pop()
        if p not in ws:
            return None
        if ws[p][0] in dirs:
            continue
        dirs.add(ws[p][0])
        todo += [q for q in ws[p][1] if q in ws]          # a path dependency outside crates/ (vendor/) is a Rust input of every test anyway
    return dirs


HELPERS_P = {"build": None, "installed": None, "wasm_module": None, "example": 0, "example_argv": 0, "build_example": 0}
CLI_HELPERS = {"cli", "cli_argv", "cli_bin"}
PLUMBING = {"cargo_util.py", "ci_prebuilt.py"}      # the helpers themselves: their calls pass the arguments of the test's own calls on


VALUE_FLAGS = {"--test", "--example", "--bin", "--bench", "--features", "-F", "--target", "--profile", "--out-dir"}      # a flag whose next argument is a value, never a package


OTHER_SELECTORS = {"--package", "--workspace", "--all", "--exclude", "--manifest-path"}      # package selectors besides -p: not read, so the packages stay unknown
ATTACHED = ("-p", "--package", "--exclude", "--manifest-path")      # `-ppa`, `-p=pa`, `--package=pa`: a selector written in one token


def attached_selector(tok: str | None) -> bool:
    return bool(tok) and tok != "-p" and tok.startswith(ATTACHED)


def literal_packages(elts: list[ast.expr]) -> set[str] | None:
    """The `-p` values of one argument list. A variable is allowed only after a flag that takes a value (`--test NAME`) or after `--` (the
    arguments of the program); anywhere else it could hold `-p` or a package, so the packages stay unknown. None also for a `*args`, no `-p`,
    a `-p` not followed by a string, or another package selector before `--`."""
    strs = [a.value if isinstance(a, ast.Constant) and isinstance(a.value, str) else None for a in elts]
    out: set[str] = set()
    after_dd = False
    for i, a in enumerate(elts):
        if isinstance(a, ast.Starred):
            return None
        if strs[i] == "--":
            after_dd = True
        elif (strs[i] in OTHER_SELECTORS or attached_selector(strs[i])) and not after_dd:
            return None
        elif strs[i] is None and not after_dd and not (i and strs[i - 1] in VALUE_FLAGS):
            return None
        elif strs[i] == "-p" and not after_dd:
            if i + 1 >= len(strs) or strs[i + 1] is None:
                return None
            out.add(strs[i + 1])
    return out or None


def packages_in(text: str) -> set[str] | None:
    """The packages the cargo calls of one source name with literal packages; None when one call hides its packages (see literal_packages)."""
    try:
        tree = ast.parse(text)
    except SyntaxError:
        return None
    out: set[str] = set()
    for n in ast.walk(tree):
        if isinstance(n, ast.Call):
            fn = n.func.id if isinstance(n.func, ast.Name) else n.func.attr if isinstance(n.func, ast.Attribute) else ""
            if fn in CLI_HELPERS:
                out.add("mzlab-cli")
            elif fn in HELPERS_P:
                at = HELPERS_P[fn]
                if at is not None:
                    a = n.args[at] if len(n.args) > at else None
                    if not (isinstance(a, ast.Constant) and isinstance(a.value, str)):
                        return None
                    out.add(a.value)
                else:      # a helper call stays strict: every argument literal (a variable could be a package or a feature that adds one)
                    args = [a.value if isinstance(a, ast.Constant) and isinstance(a.value, str) else None for a in n.args]
                    if None in args or "-p" not in args or args.index("-p") + 1 >= len(args) or any(attached_selector(a) for a in args):
                        return None
                    out.update(args[i + 1] for i, a in enumerate(args) if a == "-p" and i + 1 < len(args))
        elif isinstance(n, (ast.List, ast.Tuple)) and n.elts and isinstance(n.elts[0], ast.Constant) and n.elts[0].value == "cargo":
            got = literal_packages(n.elts)
            if got is None:
                return None
            out |= got
    return out


@lru_cache(maxsize=None)
def test_packages(test: Path) -> frozenset[str] | None:
    """The packages a cargo-calling test builds (its own calls and those of the tests/ and tools/ modules it imports), or None when they cannot
    be read: a non-literal call, a cargo string with no `-p`, or no call found at all (the test then counts every Rust input, as before)."""
    pk: set[str] = set()
    for p, text in helpers(test):
        if p.name in PLUMBING or p.suffix != ".py" or not CARGO.search(text):
            continue
        got = packages_in(text)
        if got is None:
            return None
        pk |= got
    return frozenset(pk) if pk else None


@lru_cache(maxsize=None)
def crate_dirs(test: Path) -> frozenset[str] | None:
    """The crate folders `test` reads: the closure of its packages, plus a crate it names by path; None when its packages are unknown."""
    pk = test_packages(test)
    dirs = closure(set(pk)) if pk else None
    if dirs is None:
        return None
    named = set(re.findall(r"crates/([\w-]+)", helpers_text(test))) & set(embedded_by_dir())      # a crate whose sources the test reads by path
    return frozenset(dirs | named)


@lru_cache(maxsize=1)
def embedded_by_dir() -> dict[str, set[str]]:
    """crate folder -> the files outside crates/ it embeds."""
    return {d.name: embedded(f"crates/{d.name}") for d in sorted((ROOT / "crates").iterdir()) if (d / "Cargo.toml").is_file()}


CRATE_FILE = re.compile(r"crates/([^/]+)/")


def selected(test: Path, files: list[str], embed: set[str], by_dir: dict[str, set[str]] | None = None) -> bool:
    """Does this diff need `test`? Only the tests that call cargo are ever left out. A test whose builds are known (crate_dirs) counts a crate
    file or an embedded file only when it belongs to one of the crates it builds; the other Rust inputs (lockfile, toolchain, vendor) always count."""
    if not calls_cargo(test):
        return True
    rel = test.relative_to(ROOT).as_posix()
    text = helpers_text(test)
    prefixes = [rx for words, rx in AREAS.items() if re.search(words, text)]
    app = bool(DESKTOP_WORDS.search(text))
    dirs = crate_dirs(test) if by_dir is not None else None
    if dirs is not None and not app:
        mine = set().union(*(by_dir.get(d, set()) for d in dirs))
        def rust(f: str) -> bool:
            m = CRATE_FILE.match(f)
            return m.group(1) in dirs if m else (f in mine or any(rx.match(f) for rx in RUST_INPUTS))
        return any(f == rel or rust(f) or any(rx.match(f) for rx in prefixes) for f in files)
    return any(f == rel or f in embed or rust_input(f, app) or any(rx.match(f) for rx in prefixes) for f in files)


def rust_input(f: str, app: bool) -> bool:
    """A Rust input of a test: any of RUST_INPUTS, except the native sources of the desktop app for a test that never names it."""
    return any(rx.match(f) for rx in RUST_INPUTS) and (app or not DESKTOP_NATIVE.match(f))


def tests() -> list[Path]:
    return sorted((ROOT / "tests").glob("test_*.py"))


def reduces(files: list[str]) -> bool:
    """False (select everything) for no file, a file outside the known areas and Rust inputs, or a non-test file of tests/ (conftest, helpers, golden data)."""
    for f in files:
        if f.startswith("tests/") and not re.fullmatch(r"tests/test_[^/]+\.py", f):
            return False
        if not (any(rx.match(f) for rx in KNOWN) or any(rx.match(f) for rx in RUST_INPUTS) or re.fullmatch(r"tests/test_[^/]+\.py", f)):
            return False
    return bool(files)


def left_out(files: list[str]) -> list[str]:
    for f in (helpers, test_packages, crate_dirs, workspace, embedded_by_dir):
        f.cache_clear()                               # ROOT may have changed (the tests point it at a fake repository)
    if not reduces(files):
        return []
    embed, by_dir = embedded(), embedded_by_dir()
    return [t.relative_to(ROOT).as_posix() for t in tests() if not selected(t, files, embed, by_dir)]


def changed(base: str) -> list[str]:
    out = subprocess.run(["git", "diff", "--name-only", "--no-renames", "-z", base, "HEAD"], check=True, capture_output=True, encoding="utf-8").stdout
    return [f for f in out.split("\0") if f]


def emit(**kv: str) -> None:
    for k, v in kv.items():
        print(f"{k}={v}")
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as f:
            f.writelines(f"{k}={v}\n" for k, v in kv.items())


def group_needed(group: str, out: list[str]) -> bool:
    """Does a selected cargo test need a build of this prebuilt group? A test whose packages are unknown needs every group."""
    import ci_prebuilt
    want = {k.split("|")[1] for line in ci_prebuilt.GROUPS.get(group, []) for k in ci_prebuilt.canon(line.split())}
    for t in tests():
        if not calls_cargo(t) or t.relative_to(ROOT).as_posix() in out:
            continue
        pk = test_packages(t)
        if pk is None or pk & want or not want:
            return True
    return False


def main(argv: list[str]) -> int:
    group = ""
    if "--group" in argv:
        i = argv.index("--group")
        group, argv = (argv[i + 1] if i + 1 < len(argv) else ""), argv[:i] + argv[i + 2:]
    build = argv[:1] == ["--build"]
    base = (argv[1:] if build else argv)[:1]
    out: list[str] = []
    every = True  # no cargo test is selected -> prebuilt has nothing to do
    try:
        if os.environ.get("GITHUB_EVENT_NAME") == "pull_request" and base and base[0] and not re.fullmatch(r"0+", base[0]):
            files = changed(base[0])
            out = left_out(files)
            every = not reduces(files) or any(calls_cargo(t) and t.relative_to(ROOT).as_posix() not in out for t in tests())
            if build and group and every and reduces(files):
                every = group_needed(group, out)
    except (subprocess.CalledProcessError, OSError):
        out, every = [], True
    if build:
        if not every:
            emit(solo="true")
        return 0
    emit(ignore=" ".join(f"--ignore={f}" for f in out), cargo="true" if every else "false")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
