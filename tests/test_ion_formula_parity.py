"""A metal complex with nested groups (`Zn(HCOO)(CH3CN)2`) gets its isotope pattern (also as the known part of a heavier ion, `--mass`) and its mass in the three halves: `mzlab-cli ion pattern` / `ion mz` (the app and the CLI, one Rust function)
and the engine .wasm `ion_pattern` / `formula_mz` (the site, run by node) answer the same bytes, and an unreadable formula gives the same error key on both. Before the fix `Zn` was read as `ZN`
(an element outside the 14 of the small mass table) and the page had no pattern. Fails, never skips, in CI when a tool is missing; skipped only on a machine without cargo, wasm-bindgen or node."""
import json
from pathlib import Path

import pytest
from cargo_util import CommandError, cli, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()
FORMULAS = ["Zn(HCOO)(CH3CN)2", "zn(hcoo)(ch3cn)2", "C9H8O4", "Mg(HCOO)2", "Fe(C5H5)2", "CuSO4", "CoCl2", "NiCl2", "Ca(HCOO)2", "CdCl2", "HgCl2", "CH3OH", "CO", "HCN", "NO"]


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("ionformula")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")))
    return d / "pkg"


def site(pkg, what, formula, adduct, *mass):
    try:
        return run("node", str(ROOT / "tests" / "ion_formula_node.js"), str(pkg), what, formula, adduct, *mass).stdout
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


@pytest.mark.parametrize("formula,adduct,mass", [("ZnO", "[M]+", "400"), ("(ZnO)2", "[M+H]+", "512.25"), ("C6H5Cl", "[M-H]-", "111.0007"), ("Fe", "[M+2H]2+", "300")])
def test_a_known_part_with_a_total_mass_is_the_same_on_the_site_and_in_the_cli(pkg, formula, adduct, mass):
    got = site(pkg, "pattern", formula, adduct, mass)
    d = json.loads(got)
    assert d["schema"] == "ion_pattern/1" and d["mass"] == float(mass) and all(d["n"][el] >= k for el, k in d["rest"].items()), d
    assert cli("ion", "pattern", formula, adduct, "--mass", mass, "--json").stdout.strip() == got.strip()


def test_zinc_oxide_at_400_keeps_the_zinc_sticks_over_an_organic_rest(pkg):
    d = json.loads(site(pkg, "pattern", "ZnO", "[M]+", "400"))
    assert d["rest"] == {"C": 15, "H": 20, "N": 4, "O": 4} and d["n"]["Zn"] == 1 and d["n"]["O"] == 5, d
    by = {p["off"]: p for p in d["peaks"]}
    assert by[0]["mz"] == 400 and by[0]["abundance_pct"] == 100 and by[2]["abundance_pct"] > 50 and 15 < by[1]["abundance_pct"] < 25, d["peaks"]


@pytest.mark.parametrize("mass,key", [("60", "err.iso.massLow"), ("heavy", "err.iso.mass"), ("-5", "err.iso.mass")])
def test_a_total_mass_that_cannot_be_has_the_same_error_key(pkg, mass, key):
    assert key in site(pkg, "pattern", "ZnO", "[M]+", mass)
    with pytest.raises(CommandError) as e:
        cli("ion", "pattern", "ZnO", "[M]+", "--mass", mass, "--json")
    assert key in e.value.stdout


def test_the_mass_is_the_same_and_has_the_zinc(pkg):
    got = site(pkg, "mz", "Zn(HCOO)(CH3CN)2", "[M+H]+")
    d = json.loads(got)
    assert d["formula"] == "C5H7N2O2Zn" and abs(d["neutral_da"] - 190.9799) < 1e-3, d
    assert cli("ion", "mz", "Zn(HCOO)(CH3CN)2", "--adduct", "[M+H]+").stdout.strip() == got.strip()


@pytest.mark.parametrize("formula,key", [("(", "err.formula.unreadable"), ("Xx2", "err.formula.element"), ("Zn)", "err.formula.parens")])
def test_an_unreadable_formula_has_the_same_error_key(pkg, formula, key):
    assert key in site(pkg, "pattern", formula, "[M]+")
    with pytest.raises(CommandError) as e:
        cli("ion", "pattern", formula, "[M]+", "--json")
    assert key in e.value.stdout


@pytest.mark.parametrize("typed,closed", [("(ZnO", "ZnO"), ("Zn(HCOO", "Zn(HCOO)"), ("Ca(OH", "Ca(OH)")])
def test_a_group_left_open_is_closed_at_the_end(pkg, typed, closed):
    got = site(pkg, "pattern", typed, "[M]+")
    assert got == site(pkg, "pattern", closed, "[M]+")
    assert cli("ion", "pattern", typed, "[M]+", "--json").stdout.strip() == got.strip()


@pytest.mark.parametrize("formula,hill", [("Fe(C5H5)2", "C10H10Fe"), ("CoCl2", "Cl2Co"), ("CuSO4", "CuO4S"), ("CO", "CO"), ("CH3OH", "CH4O"), ("HCN", "CHN"), ("NO", "NO")])
def test_a_metal_with_an_element_first_letter_and_the_organic_pairs_are_read(pkg, formula, hill):
    got = site(pkg, "mz", formula, "[M+H]+")
    assert json.loads(got)["formula"].startswith(hill), got
    assert cli("ion", "mz", formula, "--adduct", "[M+H]+").stdout.strip() == got.strip()
