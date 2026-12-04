"""Zn and Mn (64Zn, 55Mn) are in the element table of the Rust engine and of the Python reference: the five metal dithiocarbamate fungicides of the catalogue
get the same neutral mass in the Python reference, in `mzlab-cli ion mz` (app and CLI) and in the engine .wasm (site). Fails, never skips, in CI when a tool is missing."""
import json
from pathlib import Path

import pytest
from cargo_util import cli, run, wasm_leg, wasm_module

from mzlab.chem import elements

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()
FORMULAS = ["C6H12N2S4Zn", "C5H8N2S4Zn", "C4H6MnN2S4", "C4H6N2S4Zn", "C8H12MnN4S8Zn", "Zn", "Mn"]


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("metalmass")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")))
    return d / "pkg"


def test_the_monoisotopic_masses_are_the_two_isotopes():
    assert abs(elements.MASS["Zn"] - 63.929142) < 1e-6 and abs(elements.MASS["Mn"] - 54.938045) < 1e-6


@pytest.mark.parametrize("formula", FORMULAS)
def test_the_mass_is_the_same_in_python_the_cli_and_the_site(pkg, formula):
    got = run("node", str(ROOT / "tests" / "ion_formula_node.js"), str(pkg), "mz", formula, "[M+H]+").stdout
    assert cli("ion", "mz", formula, "--adduct", "[M+H]+").stdout.strip() == got.strip()
    assert abs(json.loads(got)["neutral_da"] - elements.mass(elements.parse_formula(formula))) < 5e-5, got
