"""The `nominal` preset of `features.detect` (nominal-resolution triple quadrupole: lower floor and height, wider grid merge) acts in the mzFinder `.wasm` (through Node) exactly as in
the native engine: every `.mzfeatf` and the `series.mzfeat` of a synthetic unit-resolution series have the same bytes with the preset's layer as with the default recipe, and the
preset writes other bytes than the default. The preset values are read from the committed step export, the one source the site, the app and the CLI share. Skipped without cargo,
wasm-bindgen or node only outside CI: in CI a missing tool or a missing numpy FAILS the test (this is the wasm leg of the parity rule for the preset). The `unit` preset named after the
instrument (detection, alignment and gap filling, ±0.5 Da) is held to the same rule on the same series."""
import json
import os
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pytest
from cargo_util import build, cli, wasm_leg, wasm_module
from panel_recipe import PANEL_NOMINAL, PANEL_NOMINAL_TEXT

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


def run(*a):
    return subprocess.run(a, cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout


def preset_layer(preset):
    """The recipe text of the browser runner for a plan that names `preset` on `features.detect`: the values of the preset as one layer."""
    steps = json.loads((ROOT / "docs/schemi/steps-1.json").read_text(encoding="utf-8"))
    detect = next(s for s in steps if s["id"] == "features.detect")
    return json.dumps({"fill": True, "layers": [{"step": "features.detect", "params": detect["presets"][preset]["params"]}]})


@pytest.fixture(scope="module")
def built(tmp_path_factory):
    try:
        import numpy  # noqa: F401  (tools/lr_synthetic.py needs it)
    except ImportError:
        if os.environ.get("CI"):
            pytest.fail("numpy is missing: the wasm leg of the nominal preset cannot be skipped in CI")
        pytest.skip("numpy not available")
    root = tmp_path_factory.mktemp("nominal")
    with ThreadPoolExecutor(2) as pool:
        made = pool.submit(run, "python3", "tools/lr_synthetic.py", str(root / "ser"), "--drift-series", "centroid", "--jitter", "0.3")
        build("-p", "mzlab-feat-wasm", "--example", "native", runner=run)
        module = wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", runner=run)
        made.result()
    files = sorted(str(p) for p in (root / "ser").glob("drift-s*.mzML"))
    listed = json.loads(cli("file", "index", "--cache", str(root / "cache"), *files).stdout)["files"]
    idx = [str(root / "cache" / f["key"]) for f in listed]
    assert len(idx) == 8
    pkg = root / "pkg"
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(pkg), str(module))
    return root, idx, pkg


def both(root, idx, pkg, name, recipe):
    """(native dir, wasm dir) of the same recipe, the printed SHA-256 lines already compared."""
    nat_dir, wasm_dir = root / f"{name}_nat", root / f"{name}_wasm"
    nat_dir.mkdir(exist_ok=True)
    wasm_dir.mkdir(exist_ok=True)
    nat = run("target/release/examples/native", str(nat_dir), *idx, "--recipe", recipe)
    got = run("node", str(ROOT / "tests" / "feat_wasm_node.js"), str(pkg), str(wasm_dir), *idx, "--recipe", recipe)
    assert got == nat
    return nat_dir, wasm_dir


def test_the_nominal_preset_gives_the_same_bytes_in_node_and_native_and_not_those_of_the_default(built):
    root, idx, pkg = built
    nom_n, nom_w = both(root, idx, pkg, "nominal", preset_layer("nominal"))
    def_n, def_w = both(root, idx, pkg, "default", "")
    names = sorted(p.name for p in nom_n.iterdir())
    assert "series.mzfeat" in names and len(names) == 9
    for f in names:
        assert (nom_n / f).read_bytes() == (nom_w / f).read_bytes(), f
        assert (def_n / f).read_bytes() == (def_w / f).read_bytes(), f
    assert (nom_n / "series.mzfeat").read_bytes() != (def_n / "series.mzfeat").read_bytes()


def test_the_recipe_the_panel_writes_gives_the_bytes_of_the_cli_recipe_in_node_and_native(built):
    root, idx, pkg = built
    page_n, page_w = both(root, idx, pkg, "page", PANEL_NOMINAL_TEXT)
    cli_n, cli_w = both(root, idx, pkg, "clirecipe", json.dumps({"polarity": 1, "preset": "nominal"}))      # the panel always names the polarity; the profile is the only other difference
    names = sorted(p.name for p in page_n.iterdir())
    assert "series.mzfeat" in names and names == sorted(p.name for p in cli_n.iterdir())
    for f in names:
        assert (page_n / f).read_bytes() == (cli_n / f).read_bytes() == (page_w / f).read_bytes() == (cli_w / f).read_bytes(), f
    # the profile's numbers are not overridden by the panel's: a recipe that also names the high-resolution height writes other bytes
    over_n, _ = both(root, idx, pkg, "over", json.dumps({**PANEL_NOMINAL, "min_height": 2e5}))
    assert (over_n / "series.mzfeat").read_bytes() != (page_n / "series.mzfeat").read_bytes()


def test_the_features_command_gives_the_same_table_for_the_recipe_of_the_panel_and_for_the_profile_alone(built, tmp_path):
    root, _, _ = built
    files = sorted(str(p) for p in (root / "ser").glob("drift-s*.mzML"))
    page, alone = tmp_path / "page.json", tmp_path / "alone.json"
    page.write_text(PANEL_NOMINAL_TEXT, encoding="utf-8")
    alone.write_text(json.dumps({"polarity": 1, "preset": "nominal"}), encoding="utf-8")
    assert cli("features", *files, "--params", str(page)).stdout == cli("features", *files, "--params", str(alone)).stdout


def test_the_unit_instrument_preset_gives_the_same_bytes_in_node_and_native_and_its_tolerance_acts(built):
    root, idx, pkg = built
    steps = json.loads((ROOT / "docs/schemi/steps-1.json").read_text(encoding="utf-8"))
    presets = {s["id"]: s.get("presets", {}) for s in steps}
    chain = ("features.detect", "features.align", "features.gapfill")
    layers = [{"step": s, "params": presets[s]["unit"]["params"]} for s in chain]
    unit_n, unit_w = both(root, idx, pkg, "unit", json.dumps({"fill": True, "layers": layers}))
    lr_n, _ = both(root, idx, pkg, "lr", preset_layer("lr"))
    names = sorted(p.name for p in unit_n.iterdir())
    assert "series.mzfeat" in names
    for f in names:
        assert (unit_n / f).read_bytes() == (unit_w / f).read_bytes(), f
    # the detection writes the values of lr; the ±0.5 Da of the table is what changes the series
    assert presets["features.detect"]["unit"]["params"] == presets["features.detect"]["lr"]["params"]
    assert (unit_n / "series.mzfeat").read_bytes() != (lr_n / "series.mzfeat").read_bytes()


def test_the_measured_levels_give_the_same_bytes_in_node_and_native_and_an_explicit_value_wins(built):
    """The floor and the minimum height of a unit-resolution file are measured on its own intensities (LR-MEASURED-DEFAULT): the default recipe gives the same bytes in
    the `.wasm` and the native engine; the same levels written as the user's own values give the same bytes again, and they are not the bytes of the measured ones."""
    root, idx, pkg = built
    measured_n, measured_w = both(root, idx, pkg, "measured", "")
    own_n, own_w = both(root, idx, pkg, "own", json.dumps({"floor": 3000, "min_height": 7000}))
    for f in sorted(p.name for p in measured_n.iterdir()):
        assert (measured_n / f).read_bytes() == (measured_w / f).read_bytes(), f
        assert (own_n / f).read_bytes() == (own_w / f).read_bytes(), f
    assert (measured_n / "series.mzfeat").read_bytes() != (own_n / "series.mzfeat").read_bytes()
