"""Path filters of the `changes` jobs of rust.yml and sito-rust.yml, derived from the code so a file a check depends on can never leave it out.
`python3 tools/ci_inputs.py rust BASE HEAD` prints `rust=` and `core=`, `... site BASE HEAD` prints `run=` (true|false); the workflows append the lines to $GITHUB_OUTPUT.
A git failure or any error prints every flag true (the check runs). The diff uses --no-renames, so a moved file counts at its old and its new path.
Rust inputs: the crates, lockfile, toolchain, vendor, cargo config, a few tools, the files the crates embed (include_str!/include_bytes!/include!) and every repository path a crate source
names in a string literal (tests/golden, tests/dati, tests/data, mzlab/web, docs/schemi, tools/...). `core` is the same for the crates that rust-core tests only.
Site inputs: the crates (they become .wasm), the web interface and its data, the tools the sito-wasm-* and sito-e2e steps call (read from sito-rust.yml, then their imports and script
calls), tools/moduli/, the toolchain files, docs/schemi/ (build_site.py copies it) and the same crate inputs."""
import re
import subprocess
import sys
from functools import cache
from pathlib import Path

import ci_pytest_aree as aree

ROOT = Path(__file__).resolve().parents[1]
CORE_CRATES = ("mzlab-core", "mzlab-lettori", "mzlab-lib", "mzlab-mol", "mzlab-target")
BUILD_INPUTS = r"Cargo\.|rust-toolchain\.toml$|vendor/|\.cargo/"
RUST_STATIC = re.compile(
    r"(crates/|" + BUILD_INPUTS + r"|\.github/workflows/rust\.yml$|deny\.toml$"
    r"|tools/(controlla_rust|ci_binari_test|ci_cargo_mtime|ci_cache_fresca|ci_inputs|ci_pytest_aree|feat_mirato)\.py$|tools/clippy_base\.json$"
    r"|tests/(test_feat_wasm\.py|feat_wasm_node\.js|test_guardie_memoria\.py)$)"
)
CORE_STATIC = re.compile(
    r"(crates/(" + "|".join(c.replace("-", r"\-") for c in CORE_CRATES) + r")/|" + BUILD_INPUTS + r"|\.github/workflows/rust\.yml$"
    r"|tools/(ci_binari_test|ci_cargo_mtime|ci_inputs|ci_pytest_aree)\.py$)"
)
SITE_STATIC = re.compile(
    r"(crates/|" + BUILD_INPUTS + r"|mzlab/|flow/|TP_Mine/|tests_e2e/|tests/golden/|tools/moduli/|docs/schemi/|\.github/workflows/sito-rust\.yml$)"
)
LITERAL = re.compile(r'"((?:[^"\\\n]|\\.)*)"')
TRAILING = ").,;:'"  # punctuation that follows a path in a message
SCRIPT = re.compile(r"\b([\w-]+\.(?:py|sh))\b")


def tops() -> list[str]:
    """Top-level folders a crate can name by path (everything but the crates themselves and build output)."""
    skip = {"crates", "target", "site", "node_modules", "graphify-out"}
    return sorted(p.name for p in ROOT.iterdir() if p.is_dir() and not p.name.startswith(".") and p.name not in skip)


def literal_paths(text: str, names: list[str]) -> set[str]:
    """Repository paths named in the string literals of a Rust source, cut where a `{}` placeholder starts. A path inside another crate's folder (`mzlab-feat/tests/x`) is not one;
    `../tests/x` (one level up) is the crate's own folder, `../../tests/x` and `tests/x` are the repository's."""
    rx = re.compile(r"((?:\.\./)*)(" + "|".join(map(re.escape, names)) + r")/([^\s\"{}\\]*)")
    out = set()
    for lit in LITERAL.findall(text):
        for m in rx.finditer(lit):
            before = lit[: m.start()]
            if re.search(r"[\w-]/$", before) or re.search(r"[\w-]$", before) or m.group(1).count("../") == 1:
                continue
            out.add(m.group(2) + "/" + m.group(3).rstrip(TRAILING))
    return out


@cache
def crate_inputs(crates: tuple[str, ...] = ()) -> tuple[frozenset[str], frozenset[str]]:
    """(embedded files, path prefixes read from string literals) of the given crates (every crate by default: an empty tuple)."""
    names = tops()
    embedded: set[str] = set()
    reads: set[str] = set()
    for c in crates or [p.name for p in sorted((ROOT / "crates").iterdir()) if p.is_dir()]:
        embedded |= aree.embedded(f"crates/{c}")
        for rs in (ROOT / "crates" / c).rglob("*.rs"):
            reads |= literal_paths(aree.read(rs), names)
    return frozenset(embedded), frozenset(reads)


def crates_reading(files: list[str]) -> set[str]:
    """Folder names of the crates that embed or read one of these files (what ci_crates_toccati.py adds to the crates whose own folder changed)."""
    out = set()
    for c in (p.name for p in sorted((ROOT / "crates").iterdir()) if p.is_dir()):
        emb, reads = crate_inputs((c,))
        if any(hits(f, emb, reads) for f in files):
            out.add(c)
    return out


def hits(f: str, embedded: frozenset[str], reads: frozenset[str]) -> bool:
    return f in embedded or any(f.startswith(p) for p in reads if p)


def tool_closure() -> set[str]:
    """Every tools/ file the sito-rust.yml steps run, with the tools they import or call (transitively)."""
    wf = aree.read(ROOT / ".github/workflows/sito-rust.yml")
    todo = set(re.findall(r"tools/([\w.-]+\.(?:py|sh))", wf))
    todo |= {f"{m}.py" for m in re.findall(r"\bimport (\w+)", wf) if (ROOT / "tools" / f"{m}.py").is_file()}
    seen: set[str] = set()
    while todo:
        n = todo.pop()
        if n in seen or not (ROOT / "tools" / n).is_file():
            continue
        seen.add(n)
        text = aree.read(ROOT / "tools" / n)
        todo |= {f"{m}.py" for m in re.findall(r"^\s*(?:from|import)\s+(\w+)", text, re.M)}
        todo |= set(SCRIPT.findall(text))
    return {f"tools/{n}" for n in seen}


def rust_flags(files: list[str]) -> dict[str, str]:
    emb, reads = crate_inputs()
    core_emb, core_reads = crate_inputs(CORE_CRATES)
    rust = any(RUST_STATIC.match(f) or hits(f, emb, reads) for f in files)
    core = any(CORE_STATIC.match(f) or hits(f, core_emb, core_reads) for f in files)
    return {"rust": str(rust).lower(), "core": str(core).lower()}


def site_flags(files: list[str]) -> dict[str, str]:
    emb, reads = crate_inputs()
    tools = tool_closure()
    run = any(SITE_STATIC.match(f) or f in tools or hits(f, emb, reads) for f in files)
    return {"run": str(run).lower()}


def changed(base: str, head: str) -> list[str]:
    out = subprocess.run(["git", "diff", "--name-only", "--no-renames", "-z", base, head], check=True, capture_output=True, encoding="utf-8").stdout
    return [f for f in out.split("\0") if f]


def main(argv: list[str]) -> int:
    kind = argv[0] if argv else ""
    flags = {"rust": {"rust": "true", "core": "true"}, "site": {"run": "true"}}.get(kind)
    if flags is None:
        print("usage: ci_inputs.py rust|site BASE HEAD", file=sys.stderr)
        return 2
    try:
        files = changed(argv[1], argv[2])
        flags = (rust_flags if kind == "rust" else site_flags)(files)
    except (subprocess.CalledProcessError, OSError, IndexError) as e:
        print(f"ci_inputs: {e!r}; every check runs", file=sys.stderr)
    for k, v in flags.items():
        print(f"{k}={v}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
