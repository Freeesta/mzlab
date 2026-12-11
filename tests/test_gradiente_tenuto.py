"""mzlab/web/gradiente.js: the gradient is drawn over the whole run (initial %B from time 0, last %B held to the end) and the reading holds outside the program."""
import json
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
JS = r"""
const fs = require("fs"), vm = require("vm"), path = require("path");
const win = {};
const ctx = vm.createContext({ window: win, NOMI: require(path.join(process.argv[1], "mzlab/web/nomi.js")), I18N: { t: k => k }, document: { addEventListener() {} } });
vm.runInContext(fs.readFileSync(path.join(process.argv[1], "mzlab/web/gradiente.js"), "utf8"), ctx);
const G = win.GRADIENTE, m = { points: [{ t: 2, b: 5 }, { t: 40, b: 100 }, { t: 44, b: 100 }, { t: 45, b: 5 }], run_time: 48 };
process.stdout.write(JSON.stringify({
  full: G.full(m, 50), late: G.full(m, 30), delayed: G.full(m, 49, -1), plain: G.full({ points: [{ t: 0, b: 10 }, { t: 5, b: 90 }] }, 5),
  before: G.at(m, 0.5), mid: G.at(m, 21), after: G.at(m, 47),
}));
"""


@pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")
def test_gradient_spans_the_whole_run():
    r = subprocess.run(["node", "-e", JS, str(ROOT)], capture_output=True, text=True, check=False)
    assert r.returncode == 0, r.stderr[-2000:]
    o = json.loads(r.stdout)
    # starts at 0 with the first %B, ends at the axis end (or the run time if later) with the last %B
    assert o["full"][0] == {"t": 0, "b": 5} and o["full"][-1] == {"t": 50, "b": 5} and len(o["full"]) == 6
    assert o["late"][-1] == {"t": 48, "b": 5}
    assert o["delayed"][0] == {"t": -1, "b": 5}
    # a program that already covers the run gets no extra point
    assert o["plain"] == [{"t": 0, "b": 10}, {"t": 5, "b": 90}]
    assert o["before"] == {"b": 5, "held": True} and o["after"] == {"b": 5, "held": True}
    assert abs(o["mid"]["b"] - 52.5) < 1e-9 and "held" not in o["mid"]
