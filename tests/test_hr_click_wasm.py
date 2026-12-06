"""The click on a high-resolution trace in the site: the engine .wasm (`hr_click`, through Node, as peaks-worker.js calls it) writes byte for byte the JSON of
`mzlab-cli peak auto --set click=1` on the golden trace of mzlab-core (crates/mzlab-core/tests/data/hr_click_golden.*) for the default guard, a guard that
refuses every peak and the same forced; the CLI exits 0 / 1 / 0. Skipped on a machine without cargo, wasm-bindgen or node; in CI a missing tool fails."""
import json
from pathlib import Path

import pytest
from cargo_util import build, cli_argv, run, wasm_leg

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "crates" / "mzlab-core" / "tests" / "data"
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()

NODE = """const [dir, csv, guard] = process.argv.slice(2);
const w = require(dir + '/mzlab_wasm.js');
const rows = require('fs').readFileSync(csv, 'utf8').trim().split('\\n').slice(1).map(l => l.split(',').map(Number));
const f = a => new Float64Array(a);
process.stdout.write(w.hr_click(f(rows.map(r => r[0])), f(rows.map(r => r[1])), 0, 6, f([5, 5]), f(JSON.parse(guard))));"""

# (guard of the page [min_points, min_sn, reach, force], the --set of the CLI, exit code)
CASES = [([5, 3, 0.25, 0], [], 0),
         ([200, 1e9, 0.25, 0], ["--set", "min_points=200", "--set", "min_sn=1e9"], 1),
         ([200, 1e9, 0.25, 1], ["--set", "min_points=200", "--set", "min_sn=1e9", "--set", "force=1"], 0)]


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    w = tmp_path_factory.mktemp("hrclick")
    build("-p", "mzlab-cli")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(w / "pkg"), "target/wasm32-unknown-unknown/release/mzlab_wasm.wasm")
    (w / "run.js").write_text(NODE, encoding="utf-8")
    return w


@pytest.mark.parametrize("guard,sets,code", CASES)
def test_the_wasm_click_is_the_cli_json_byte_for_byte(pkg, guard, sets, code):
    csv = DATA / "hr_click_golden.csv"
    site = run("node", str(pkg / "run.js"), str(pkg / "pkg"), str(csv), json.dumps(guard)).stdout
    golden = (DATA / "hr_click_golden.txt").read_text(encoding="utf-8").splitlines()[CASES.index((guard, sets, code))]
    assert site == golden
    import subprocess
    out = subprocess.run(cli_argv("peak", "auto", str(csv), "--from", "0", "--to", "6", "--set", "click=1", *sets), capture_output=True, text=True, cwd=ROOT)
    assert out.returncode == code, out.stderr[-400:]
    # kept: the bytes of the page; every peak refused: the contract's error/1 whose `report` carries those same bytes
    assert out.stdout == site + "\n" if code == 0 else (json.loads(out.stdout)["code"] == 1 and site in out.stdout), out.stdout[:300]
