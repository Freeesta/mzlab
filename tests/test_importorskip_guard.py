"""A `pytest.importorskip` of tests/ must name a package that `pip install -e .[test]` installs (a test that CI skips cannot fail), or be listed here with its reason."""
import re
import tomllib
from pathlib import Path

RAIZ = Path(__file__).resolve().parent.parent
# module -> why CI may skip it; each is also named in docs/agenti/test.md
ALLOWED = {
    "rdkit": "live RDKit leg: the Rust side is compared with the committed golden in every run (tests/test_interp_riferimento.py)",
    "rdkit.Chem": "optional drawing cross-check (tests/test_mol_draw_file.py, docs/agenti/mol-draw.md)",
}


def package(spec):
    return re.split(r"[<>=!~\[ ;]", spec, maxsplit=1)[0].lower().replace("-", "_")


def test_every_importorskip_is_installed_or_allow_listed():
    proj = tomllib.loads((RAIZ / "pyproject.toml").read_text())["project"]
    installed = {package(s) for s in proj["dependencies"] + proj["optional-dependencies"]["test"]}
    bad = []
    for f in sorted((RAIZ / "tests").glob("*.py")):
        if f.name == Path(__file__).name:
            continue
        for name in re.findall(r"importorskip\(\s*[\"']([\w.]+)[\"']", f.read_text(encoding="utf-8")):
            if name.split(".")[0].lower() not in installed and name not in ALLOWED:
                bad.append(f"{f.name}: {name}")
    assert not bad, f"skipped in CI and not installed by the test extra: {bad}"
    assert all(ALLOWED.values())
