"""Restored manual windows must never yield a report with a missing hidden sample."""
from pathlib import Path
import subprocess


def test_hidden_trace_is_retried_before_reporting():
    code = r"""
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const trace = key => ({key, x: [1, 2], y: [3, 4]});
const panel = {id: 1, title: "XIC", _a: {sr: [trace("a")]}, ints: [{k: 0, key: "a", a: 1, b: 2}]};
let attempts = 0;
const sizes = [];
Object.assign(globalThis, {
  window: globalThis, ESP: {mrm: () => false}, SAMPLES: {kindOf: () => "sample"}, ptitle: t => t,
  E: {panels: [panel], files: [{file: "a"}, {file: "b"}]}, MANINT: {opts: () => "", wrap: w => w},
  seriesOf: async p => {
    assert.equal(p._only, 1);
    if (++attempts === 1) throw new Error("offline");
    return [trace("b")];
  },
  fetch: async (url, opts) => {
    sizes.push(JSON.parse(JSON.parse(opts.body).windows).length);
    return {ok: true, text: async () => "rows"};
  }
});
await import("data:text/javascript;base64," + readFileSync("integrazioni-tracce.js").toString("base64"));
assert.equal(await MANTR.sync(), true);
panel.ints.push({k: 1, key: "b", a: 1, b: 2});
assert.equal(await MANTR.sync(), null);
assert.equal(MANTR.csv(), "");
assert.equal(await MANTR.sync(), true);
assert.equal(await MANTR.sync(), false);
assert.deepEqual(sizes, [1, 2]);
assert.equal(attempts, 2);
"""
    subprocess.run(["node", "--input-type=module", "-e", code], cwd=Path(__file__).resolve().parents[1] / "mzlab/web", check=True)
