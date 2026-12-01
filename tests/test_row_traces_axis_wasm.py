"""ROW-TRACES-AXIS: `row_traces/2` follows the mass axis and the polarity of the table, and the three routes agree byte for byte: the .wasm (through Node), the native example
(the function of the app) and `mzlab-cli table row --traces` without `--ppm` give the same text for a row of a unit-resolution table (XIC in the Da window of the table, apex held) and for
a row of a negative table made from a file whose scans alternate in polarity (the traces come from the negative scans). Synthetic data only. Skipped without cargo, wasm-bindgen, node
or numpy only outside CI: in CI a missing tool FAILS the test (the wasm leg is not skippable there)."""
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest
from cargo_util import build, cli, wasm_module

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
TOOLS = all(shutil.which(x) for x in ("cargo", "wasm-bindgen", "node"))
CI = bool(os.environ.get("GITHUB_ACTIONS"))
pytestmark = pytest.mark.skipif(not TOOLS and not CI, reason="cargo, wasm-bindgen or node not available")
SHIFT = 0.3
# (m/z, apex RT, amplitude, negative scans): the unit-resolution series holds the three first in positive scans; the switching series holds them in the negative scans
# and the same first m/z at another RT in the positive scans, which a table detected in the negative polarity must not draw
IONS = [(241.0, 9.0, 3.0e6), (257.0, 7.4, 1.2e6), (289.0, 4.4, 8.0e5)]
POSITIVE_TWIN = (241.0, 6.0, 1.0e6)


def run(*a, env=None):
    return subprocess.run(a, cwd=ROOT, check=True, capture_output=True, encoding="utf-8", env=env).stdout


def test_the_tools_are_there_in_ci():
    assert TOOLS or not CI, "cargo, wasm-bindgen and node must be installed in CI: this test would not run"


def write_series(folder: Path, switching: bool, seed: int) -> list[str]:
    """Three files of scans every 3 s with noise peaks and the ions above; `switching`: positive and negative scans alternate and the ions are negative, plus the positive twin."""
    import numpy as np
    from dati_sintetici import _spec
    from dati_sintetici_mzml import _write

    folder.mkdir(parents=True)
    out = []
    for k in range(3):
        rng = np.random.default_rng(seed + k)
        specs, i = [], 0
        for rt in 0.5 + 0.05 * np.arange(270):
            for neg in ((False, True) if switching else (False,)):
                ions = [(m, c, a * (1 + 0.1 * k), True) for m, c, a in IONS] if switching else [(m, c, a * (1 + 0.1 * k), False) for m, c, a in IONS]
                if switching:
                    ions.append((*POSITIVE_TWIN, False))
                mz, it = list(rng.uniform(100, 400, 40)), list(3e3 * np.exp(0.4 * rng.normal(size=40)))
                for m, c, a, ion_neg in ions:
                    v = a * np.exp(-0.5 * ((rt - c) / 0.07) ** 2)
                    if ion_neg == neg and v > 100:
                        mz.append(m + SHIFT + 0.03 * rng.uniform(-1, 1)); it.append(v)
                o = np.argsort(mz)
                specs.append(_spec(i, round(float(rt) + (0.003 if neg else 0.0), 6), np.array(mz)[o], np.array(it)[o], neg=neg, filt=("- " if neg else "+ ") + "p ESI Q1MS [100.000-400.000]"))
                i += 1
        path = folder / f"u{k}.mzML"
        _write(path, specs, [])
        out.append(str(path))
    return out


def samples_json(names):
    rows = [{"blank_kind": None, "compound": "", "concentration": None, "concentration_unit": None, "file": n, "injection_order": i + 1, "istd": False, "kind": "sample", "note": "",
             "replicate": 1, "series": "", "sha256": "00" * 32, "time": None, "time_confirmed": False, "time_min": None, "time_unit": "min"} for i, n in enumerate(names)]
    return json.dumps({"schema": "samples/1", "samples": rows})


@pytest.fixture(scope="module")
def built(tmp_path_factory):
    try:
        import numpy  # noqa: F401
    except ImportError:
        if CI:
            raise
        pytest.skip("numpy not available")
    root = tmp_path_factory.mktemp("axis")
    build("-p", "mzlab-feat-wasm", "--example", "native", runner=run)
    build("-p", "mzlab-feat-table-wasm", "--example", "table", runner=run)
    module = wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-feat-table-wasm", runner=run)
    pkg = root / "pkg"
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(pkg), str(module))
    return root, pkg


def table_of(root, name, switching, seed, recipe):
    """(table, samples file, index folder, index files) of a series built here: the index of `u0.mzML` is `idx/u0.mzidx`, as `table row --index` finds it."""
    files = write_series(root / f"{name}-src", switching, seed)
    listed = json.loads(cli("file", "index", "--cache", str(root / f"{name}-cache"), *files).stdout)["files"]
    folder = root / f"{name}-idx"
    folder.mkdir()
    idx = []
    for f, mzml in zip(listed, files):
        dest = folder / (Path(mzml).stem + ".mzidx")
        shutil.copy2(root / f"{name}-cache" / f["key"], dest)
        idx.append(str(dest))
    series = root / f"{name}-series"
    series.mkdir()
    run("target/release/examples/native", str(series), *idx, "--recipe", recipe)
    samples = root / f"{name}-samples.json"
    samples.write_text(samples_json([Path(f).name for f in files]))
    return series / "series.mzfeat", samples, folder, idx


def row_near(table, samples, mz, rt):
    """The id of the row nearest `(mz, rt)`: the rows are read one by one until the table has no more (exit 5)."""
    best = (1e9, None)
    for n in range(1, 400):
        p = subprocess.run([*__import__("cargo_util").cli_argv("table", "row", str(table), "--id", str(n), "--samples", str(samples))], cwd=ROOT, capture_output=True, encoding="utf-8")
        if p.returncode == 5:
            break
        row = json.loads(p.stdout)
        d = abs(row["mz"] - mz) + abs(row["rt"] - rt)
        best = min(best, (d, n))
    assert best[1] is not None and best[0] < 0.5, best
    return best[1]


def three_routes(root, pkg, name, table, samples, folder, idx, row_id):
    """row_traces/2 of the row from the .wasm, the native example and the CLI without --ppm, asserted equal; returns it."""
    env = {**os.environ, "MZLAB_ROW_ID": str(row_id)}
    outs = {}
    for leg, cmd in (("nat", ["target/release/examples/table"]), ("wasm", ["node", str(ROOT / "tests/feat_table_node.js"), str(pkg)])):
        out = root / f"{name}-{leg}"
        out.mkdir()
        run(*cmd, str(out), str(table), str(samples), "-", "1", *idx, env=env)
        outs[leg] = (out / "row_traces.json").read_text()
    got = cli("table", "row", str(table), "--id", str(row_id), "--samples", str(samples), "--traces", "--index", str(folder), runner=run).split("\n")[1]
    assert outs["nat"] == outs["wasm"], "the .wasm and the native function differ"
    assert got == outs["nat"], "the CLI and the native function differ"
    return json.loads(got)


def apex_of(v):
    x = v["xic"][0]
    top = max(range(len(x["y"])), key=lambda i: x["y"][i])
    return x["rt"][top], x["y"][top]


def test_a_unit_resolution_row_holds_its_apex_in_the_window_of_the_table_in_the_three_routes(built):
    root, pkg = built
    table, samples, folder, idx = table_of(root, "unit", False, 11, "")
    assert b"axis: Da {" in table.read_bytes(), "the series is unit resolution"
    rid = row_near(table, samples, 241.0 + SHIFT, 9.0)
    v = three_routes(root, pkg, "unit", table, samples, folder, idx, rid)
    assert v["window"]["unit"] == "Da" and v["window"]["value"] >= 0.1 and v["ppm"] < 0
    rt, y = apex_of(v)
    assert abs(rt - 9.0) < 0.3 and y > 1e6, (rt, y)


def test_a_negative_table_draws_the_negative_scans_of_a_switching_file_in_the_three_routes(built):
    root, pkg = built
    table, samples, folder, idx = table_of(root, "neg", True, 31, json.dumps({"polarity": -1}))
    rid = row_near(table, samples, 241.0 + SHIFT, 9.0)
    v = three_routes(root, pkg, "neg", table, samples, folder, idx, rid)
    assert v["polarity"] == -1
    rt, y = apex_of(v)
    assert abs(rt - 9.0) < 0.3, f"apex at {rt} min: the positive scans peak at {POSITIVE_TWIN[1]}"
