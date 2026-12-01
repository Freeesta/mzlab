"""A metal complex with nested groups (`Zn(HCOO)(CH3CN)2`) gets its isotope pattern and its mass in the three halves: `mzlab-cli ion pattern` / `ion mz` (the app and the CLI, one Rust function)
and the engine .wasm `ion_pattern` / `formula_mz` (the site, run by node) answer the same bytes, and an unreadable formula gives the same error key on both. Before the fix `Zn` was read as `ZN`
(an element outside the 14 of the small mass table) and the page had no pattern. Fails, never skips, in CI when a tool is missing; skipped only on a machine without cargo, wasm-bindgen or node."""
import json
import os
import shutil
from pathlib import Path

import pytest
from cargo_util import CommandError, cli, run, wasm_module

ROOT = Path(__file__).resolve().parents[1]
TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")
FORMULAS = ["Zn(HCOO)(CH3CN)2", "zn(hcoo)(ch3cn)2", "C9H8O4", "Mg(HCOO)2", "Fe(C5H5)2", "CuSO4", "CoCl2", "NiCl2", "Ca(HCOO)2", "CdCl2", "HgCl2", "CH3OH", "CO", "HCN", "NO"]


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("ionformula")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")))
    return d / "pkg"


def site(pkg, what, formula, adduct):
    try:
        return run("node", str(ROOT / "tests" / "ion_formula_node.js"), str(pkg), what, formula, adduct).stdout
    except Exception as e:  # CommandError: the thrown error is on stderr
        return str(getattr(e, "stderr", e))


@pytest.mark.parametrize("formula", FORMULAS)
def test_the_pattern_is_the_same_on_the_site_and_in_the_cli(pkg, formula):
    got = site(pkg, "pattern", formula, "[M]+")
    assert json.loads(got)["schema"] == "ion_pattern/1"
    assert cli("ion", "pattern", formula, "[M]+", "--json").stdout.strip() == got.strip()


def test_the_zinc_complex_has_the_expected_ion(pkg):
    d = json.loads(site(pkg, "pattern", "Zn(HCOO)(CH3CN)2", "[M]+"))
    assert d["n"] == {"C": 5, "H": 7, "N": 2, "O": 2, "Zn": 1} and d["z"] == 1
    assert abs(d["peaks"][0]["mz"] - 190.9794) < 1e-3 and d["peaks"][2]["abundance_pct"] > 50


def test_the_mass_is_the_same_and_has_the_zinc(pkg):
    got = site(pkg, "mz", "Zn(HCOO)(CH3CN)2", "[M+H]+")
    d = json.loads(got)
    assert d["formula"] == "C5H7N2O2Zn" and abs(d["neutral_da"] - 190.9799) < 1e-3, d
    assert cli("ion", "mz", "Zn(HCOO)(CH3CN)2", "--adduct", "[M+H]+").stdout.strip() == got.strip()


@pytest.mark.parametrize("formula,key", [("Zn(HCOO", "err.formula.unreadable"), ("Xx2", "err.formula.element"), ("Zn)", "err.formula.parens")])
def test_an_unreadable_formula_has_the_same_error_key(pkg, formula, key):
    assert key in site(pkg, "pattern", formula, "[M]+")
    with pytest.raises(CommandError) as e:
        cli("ion", "pattern", formula, "[M]+", "--json")
    assert key in e.value.stdout


@pytest.mark.parametrize("formula,hill", [("Fe(C5H5)2", "C10H10Fe"), ("CoCl2", "Cl2Co"), ("CuSO4", "CuO4S"), ("CO", "CO"), ("CH3OH", "CH4O"), ("HCN", "CHN"), ("NO", "NO")])
def test_a_metal_with_an_element_first_letter_and_the_organic_pairs_are_read(pkg, formula, hill):
    got = site(pkg, "mz", formula, "[M+H]+")
    assert json.loads(got)["formula"].startswith(hill), got
    assert cli("ion", "mz", formula, "--adduct", "[M+H]+").stdout.strip() == got.strip()
