"""Marked MS1 rows keep the completed run and share a mass window for joining and integration."""
from pathlib import Path
import subprocess


def test_marked_rows_use_run_outputs_and_profile_window():
    code = r"""
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createHash, webcrypto } from "node:crypto";
const el = () => ({click() {}, style: {}, dataset: {}, append() {}, prepend() {}, remove() {}, querySelector: el});
Object.assign(globalThis, {
  window: {MAPFEAT: {}}, MAPPA: {st: p => p, grow() {}, redraw() {}, prefs: {}, prefSave() {}},
  document: {createElement: el, querySelectorAll: () => [], addEventListener() {}, removeEventListener() {}},
  I18N: {t: k => k}, E: {files: []}, HR: {isHr: (f, level) => f.hr && level === 1, tolDa: (f, mz) => f.ppm * mz / 1e6}
});
window.HR = globalThis.HR;
if (!globalThis.crypto) globalThis.crypto = webcrypto;
if (!globalThis.File) globalThis.File = class {};
const {marked} = await import("data:text/javascript;base64," + readFileSync("mappa-tabella-run.js").toString("base64"));
// Inspect the runner's private snapshot without adding a public test API.
const live = readFileSync("../../flow/lazy/flow-live.js", "utf8");
const FLOW = {refs: (step, port) => [step.in[port]]};
new Function("globalThis", "window", "document", "localStorage", live.replace("F.live = {", "F.live = { currentFiles, filesOf,"))(
  {FLOW}, {addEventListener() {}}, document, {getItem: () => "0"});
// The live plan expands the editor's placeholder. Use those names in plan order, not map order.
const expanded = {S: {plan: {inputs: [{name:"placeholder.mzML"}]}},
  plan: {inputs: [{name:"A.mzML"}, {name:"B.mzML"}]}};
const reports = new Map([["estimate|B.mzML", "B.json"], ["estimate|A.mzML", "A.json"]]);
assert.deepEqual(FLOW.live.filesOf(reports, expanded, "estimate"), ["A.json", "B.json"]);
const filesByKey = new Map([
  ["quant.targets", {text: "file,id,area\nA,T1,5\n"}],
  ["features.union.union", {text: JSON.stringify({targets: [{id: "T1", members: [{series: "marked.csv", id: "M1"}]}]})}]
]);
const F = {
  addStep(plan, reg, id) { const s = {id, step: id, in: {}}; plan.steps.push(s); return s; },
  findStep: (plan, id) => plan.steps.find(s => s.id === id), nameOf: id => [id],
  runners: {web: {run: async () => ({table: new Uint8Array(), filesByKey})}},
  live: {state: () => ({files: new Map()})}, viewFor: () => ({open: async () => {}})
};
for (const [unit, expected] of [[false, 0.0015005], [true, 0.5]]) {
  const plan = {steps: [{id: "features.gapfill", step: "features.gapfill"}]};
  // Simulate a stale panel after a resolution change. The file must win.
  const p = {_a: {f: {ppm: 5, hr: !unit}}, ft: {unit: !unit, box: el(), F, S: {plan}}};
  const dl = el();
  p.ft.box.querySelector = s => s === '[data-ft="marked"]' ? dl : el();
  await marked(p, "id,mz,rt\nM1,300.350,5\nM2,300.100,5\n");
  for (const step of ["features.union", "quant.targets"]) {
    assert.ok(Math.abs(F.findStep(plan, step).params.da - expected) < 1e-12);
  }
  assert.deepEqual(p.ft.markedIds, ["T1"]);
  const run = F.runners.web.run;
  const csv = "id,mz,rt\nM1,500,5\n";
  let blob;
  URL.createObjectURL = b => { blob = b; return "blob:test"; };
  const checkInput = async () => {
    assert.equal(dl.hidden, false);
    dl.onclick();
    assert.equal(await blob.text(), csv);
    assert.equal(plan.inputs.find(i => i.name === "marked.csv").sha256, createHash("sha256").update(csv).digest("hex"));
  };
  let pending;
  F.runners.web.run = async () => { pending = checkInput(); await pending; throw new Error("failed rerun"); };
  await marked(p, csv);
  assert.ok(pending);
  await pending;
  await checkInput();
  assert.equal(p.ft.marked, undefined);
  assert.equal(p.ft.markedIds, undefined);
  // An alignment can succeed while the new union or quantitation is still blocked.
  for (const [union, quant, shown] of [["done", "blocked", false], ["cancelled", "reused", false], ["waiting", "skipped", false], ["reused", "done", true], ["done", "reused", true]]) {
    const nodes = [{instance:"features.union", state:union}, {instance:"quant.targets", state:quant}];
    const current = FLOW.live.currentFiles({plan, files:filesByKey}, nodes);
    F.runners.web.run = async () => ({table:new Uint8Array(), filesByKey:current});
    await marked(p, csv);
    assert.deepEqual(p.ft.markedIds, shown ? ["T1"] : undefined);
    assert.equal(FLOW.live.filesOf(current, {plan}, "quant.targets").length, Number(shown));
    assert.equal(filesByKey.size, 2, "the session cache stays available for reuse");
  }
  F.runners.web.run = run;
}
"""
    subprocess.run(["node", "--input-type=module", "-e", code], cwd=Path(__file__).resolve().parents[1] / "mzlab/web", check=True)
