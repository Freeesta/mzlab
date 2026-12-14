"""The provisional TIC of a .raw (mzlab/web/tic-nativo.js), run by node: it goes with the rpc loading the sample at that moment, a dropped or reloaded sample posts nothing,
and a failed read of the index pool leaves no unhandled rejection (the real TIC comes with the index)."""
import json
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
pytestmark = pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")

SCRIPT = r"""
import { createTicNativo } from "%s";
const posts = [], unhandled = [];
process.on("unhandledRejection", e => unhandled.push(String(e)));
const raw = name => ({ id: 1, name, nat: { c: 0, members: [{ name: name + ".raw", blob: new Blob([]) }] } });
const stats = { rt: [0, 1], tic: [5, 6], y: [5, 6] };
const run = async (build, act) => { const t = createTicNativo(() => ({ build, cancel: () => {} }), m => posts.push(m)); await act(t); await new Promise(r => setTimeout(r, 0)); };
await run(async () => ({ ok: true, stats }), t => { t.start(raw("a")); t.tell("a", 7, { frac: 0.5, phase: "scan" }); });
await run(async () => ({ ok: true, stats }), t => { t.start(raw("b")); t.drop("b"); });
await run(async () => { throw new Error("pool gone"); }, t => t.start(raw("c")));
await run(async () => ({ ok: true, stats }), t => t.start({ id: 1, name: "d", nat: { c: 0, members: [{ name: "d.wiff", blob: new Blob([]) }] } }));
console.log(JSON.stringify({ posts, unhandled }));
"""


def test_the_early_tic_follows_the_rpc_and_a_failed_read_is_quiet(tmp_path):
    r = subprocess.run(["node", "--input-type=module", "-e", SCRIPT % (ROOT / "mzlab" / "web" / "tic-nativo.js").as_uri()], capture_output=True, text=True, check=False)
    assert r.returncode == 0, r.stderr[-2000:]
    out = json.loads(r.stdout)
    assert out["unhandled"] == []
    assert out["posts"] == [{"frac": 0.5, "phase": "scan", "op": "progress", "id": 7, "early_tic": {"rt": [0, 1], "tic": [5, 6], "y": [5, 6]}}]


WARM = r"""
import { createTicNativo } from "%s";
const jobs = [], cancelled = []; let stop = null;
const stats = { rt: [0, 1], tic: [5, 6], y: [5, 6] };
const build = async job => {
  jobs.push(job.msg.op + (job.side ? ":side" : ""));
  if (job.msg.op === "warm" && job.msg.names[0] === "a.raw") {
    // the TIC, the scan at its apex, then the kept reader answers scan 3 and leaves the others to the reader
    job.onProgress({ tic: stats }); job.onProgress({ apex: new Uint8Array([5]).buffer });
    job.msg.port.onmessage = ev => job.msg.port.postMessage({ id: ev.data.id, buf: ev.data.k === 3 ? new Uint8Array([9]).buffer : null });
    return new Promise(r => { stop = r; });
  }
  return job.msg.op === "earlyscan" ? { ok: true, stats: { buf: new Uint8Array([7]).buffer } } : { ok: true, stats };
};
const posts = [], t = createTicNativo(() => ({ build, cancel: n => { cancelled.push(n); if (stop) stop({ ok: false, reason: "cancelled" }); } }), m => posts.push(m.early_tic.tic));
t.start({ id: 1, name: "a", nat: { c: 0, members: [{ name: "a.raw", blob: new Blob([]) }] } });
await new Promise(r => setTimeout(r, 0));
const one = async q => { const b = await t.scan("a", q); return b ? [...new Uint8Array(b)] : null; };
const apex = await one({ rt: 1 }), warm = await one({ k: 3 }), long = await one({ k: 4 });
t.drop("a");
console.log(JSON.stringify({ jobs, posts, apex, warm, long, cancelled, gone: await one({ k: 3 }) }));
"""


def test_the_tic_its_apex_and_a_click_come_from_the_worker_that_keeps_the_raw_open_until_the_sample_goes(tmp_path):
    r = subprocess.run(["node", "--input-type=module", "-e", WARM % (ROOT / "mzlab" / "web" / "tic-nativo.js").as_uri()], capture_output=True, text=True, check=False, timeout=60)
    assert r.returncode == 0, r.stderr[-2000:]
    out = json.loads(r.stdout)
    assert out["jobs"] == ["warm", "earlyscan"]
    assert out["posts"] == [[5, 6]]
    assert (out["apex"], out["warm"], out["long"]) == ([5], [9], [7])
    assert out["cancelled"] == ["warm\0a"]
    assert out["gone"] is None
