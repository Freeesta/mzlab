"""features.union@1 in the browser: `flow_series_csv` of the flowtab .wasm for each table, then `union_tables` of the rotte .wasm (through Node, as flow-web-union.js does) give the bytes of
`mzlab-cli flow run` on the two synthetic tables committed under crates/mzlab-feat/tests/data/union (the golden of the engine test), for the defaults and two sets of parameters, and the same error key; a positive and a negative `tp.suspects` table give the same `polarity` column and
choices; with blanks and samples wired, `flow_union_flag` of the interp .wasm adds the same contaminant columns as `flow run` and `quant union --blanks`.
Skipped without cargo, wasm-bindgen or node on a local machine; in CI it fails instead."""
import json
import shutil
from pathlib import Path

import pytest
from cargo_util import cli, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "crates" / "mzlab-feat" / "tests" / "data" / "union"
TABLES = ["a.mzfeat", "b.mzfeat"]

pytestmark, test_the_tools_are_there_in_ci = wasm_leg()
# the names of the series are in the union/1 document: the file names the native run reads (`<id>.mzfeat`, or `view-<16 hex>.mzfeat` of a table.filter view) are what the page sends
NAMES = [["a.mzfeat", "b.mzfeat"], ["view-0123456789abcdef.mzfeat", "al-2.mzfeat"]]


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("flowtab")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "flow_tab")))
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "rotte"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-rotte-wasm")))
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "interp"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-wasm", "--no-default-features", "--features", "interp")))
    return d


def named(tmp_path, names):
    d = tmp_path / "in"
    d.mkdir(parents=True, exist_ok=True)
    for src, n in zip(TABLES, names):
        shutil.copy2(DATA / src, d / n)
    return d


def wasm(pkg, params, tmp_path, names, d=None):
    d = d or named(tmp_path, names)
    out = run("node", str(ROOT / "tests" / "flowtab_union_node.js"), str(pkg / "pkg"), str(pkg / "rotte"), json.dumps(params), *[str(d / n) for n in names]).stdout
    return json.loads(out)


def native(tmp_path, params, names):
    d = named(tmp_path, names)
    plan = {"format": "mzflow/2", "inputs": [{"name": t, "type": "table"} for t in names],
            "steps": [{"id": "u", "step": "features.union@1", "in": {"table": ["file:" + t for t in names]}, "params": params}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    out = tmp_path / "out"
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(d), "--out", str(out))
    return (out / "u.csv").read_text(encoding="utf-8"), (out / "u.union.json").read_text(encoding="utf-8")


DEFAULTS = {"da": 0.5, "rt_tol": 0.1, "rt_warp": "off", "rt_gap": 0.5, "min_series": 1, "pad": 0, "polarity": "any", "origin": "off", "states": ""}


@pytest.mark.parametrize("names", NAMES)
@pytest.mark.parametrize("params", [{}, {"min_series": 2, "polarity": "+"}, {"rt_tol": 0.02, "pad": 0.05}, {"origin": "on"}, {"states": "detected,filled"}])
def test_wasm_and_cli_give_the_same_bytes(pkg, tmp_path, params, names):
    got = wasm(pkg, {**DEFAULTS, **params}, tmp_path / "w", names)
    assert (got["csv"], got["doc"]) == native(tmp_path / "n", params, names)
    if not params and names == NAMES[0]:
        assert got["csv"] == (DATA / "union.csv").read_text(encoding="utf-8")
        assert got["doc"] == (DATA / "union.json").read_text(encoding="utf-8")


def test_a_bad_value_is_the_same_key(pkg, tmp_path):
    with pytest.raises(Exception) as e:
        wasm(pkg, {**DEFAULTS, "da": 9}, tmp_path, NAMES[0])
    assert "err.union.param" in str(e.value)


def test_a_positive_and_a_negative_suspects_table_give_the_same_polarity_column(pkg, tmp_path):
    """tp.generate in each polarity -> tp.suspects -> features.union in one `flow run`; the page joins the two tables the run wrote."""
    n = tmp_path / "n"
    n.mkdir()
    (n / "parent.txt").write_text("C13H24N4O3S\n", encoding="utf-8")
    steps = [{"id": "gp", "step": "tp.generate@1", "in": {"parent": "file:parent.txt"}, "params": {"polarity": 1}},
             {"id": "gn", "step": "tp.generate@1", "in": {"parent": "file:parent.txt"}, "params": {"polarity": -1}},
             {"id": "sp", "step": "tp.suspects@1", "in": {"hypotheses": "gp.hypotheses"}},
             {"id": "sn", "step": "tp.suspects@1", "in": {"hypotheses": "gn.hypotheses"}},
             {"id": "u", "step": "features.union@1", "in": {"table": ["sp.table", "sn.table"]}}]
    (n / "plan.json").write_text(json.dumps({"format": "mzflow/2", "inputs": [{"name": "parent.txt", "type": "structure"}], "steps": steps}), encoding="utf-8")
    out = n / "out"
    cli("flow", "run", str(n / "plan.json"), "--in", str(n), "--out", str(out))
    got = wasm(pkg, DEFAULTS, tmp_path, ["sp.mzfeat", "sn.mzfeat"], d=out)
    assert (got["csv"], got["doc"]) == ((out / "u.csv").read_text(encoding="utf-8"), (out / "u.union.json").read_text(encoding="utf-8"))
    signs = {line.split(",")[4] for line in got["csv"].splitlines()[1:]}
    assert signs == {"+", "-"}
    logged = [(c["series"], c["value"]) for c in json.loads(got["doc"])["choices"] if c["what"] == "polarity_from_table"]
    assert logged == [("sp.mzfeat", "+"), ("sn.mzfeat", "-")]


BLANK = ["blanks.mzfeat", "blanks.samples.json"]


def native_flagged(tmp_path, params):
    d = named(tmp_path, NAMES[0])
    for n in BLANK:
        shutil.copy2(DATA / n, d / n)
    plan = {"format": "mzflow/2", "inputs": [{"name": t, "type": "table"} for t in NAMES[0] + BLANK[:1]] + [{"name": BLANK[1], "type": "samples"}],
            "steps": [{"id": "u", "step": "features.union@1", "in": {"table": ["file:" + t for t in NAMES[0]], "blanks": "file:" + BLANK[0], "samples": "file:" + BLANK[1]}, "params": params}]}
    (tmp_path / "plan.json").write_text(json.dumps(plan), encoding="utf-8")
    out = tmp_path / "out"
    cli("flow", "run", str(tmp_path / "plan.json"), "--in", str(d), "--out", str(out))
    return (out / "u.csv").read_text(encoding="utf-8"), (out / "u.union.json").read_text(encoding="utf-8")


@pytest.mark.parametrize("params", [{}, {"blank_fold": 1.2, "blank_tol": -0.5}])
def test_blanks_give_the_contaminant_columns_of_flow_run(pkg, tmp_path, params):
    # the page sends the join's parameters to rotte and blank_fold, blank_tol to interp (flow-web-union.js)
    plain = wasm(pkg, DEFAULTS, tmp_path / "w", NAMES[0])
    (tmp_path / "list.csv").write_text(plain["csv"], encoding="utf-8")
    flag = {"blank_fold": 3, "blank_tol": 0, **params}
    got = run("node", str(ROOT / "tests" / "flowtab_union_flag_node.js"), str(pkg / "interp"), json.dumps(flag), str(tmp_path / "list.csv"), *[str(DATA / n) for n in BLANK]).stdout
    csv, doc = native_flagged(tmp_path / "n", params)
    assert got == csv
    assert doc == plain["doc"], "union/1 keeps its bytes"
    if not params:
        assert got == (DATA / "union_flagged.csv").read_text(encoding="utf-8")
