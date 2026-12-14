"""Automatic peak history uses only completed engine records and JSON session state."""
from pathlib import Path
import subprocess

WEB = Path(__file__).resolve().parents[1] / "mzlab/web"
SETUP = r"""
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
globalThis.window = {};
const mod = await import("data:text/javascript;base64," + readFileSync("integra-originale.js").toString("base64"));
const {captureAuto, originalOf, commitEdit, protectedPeak, recalculate, restoreAuto, exclusion, isExcluded} = mod;
assert.equal(window.INTORIGINAL.restoreAuto, restoreAuto);
const picchi = readFileSync("picchi.js", "utf8");
const clash = runInNewContext(picchi.slice(picchi.indexOf("const INT_EPS"), picchi.indexOf("function nearMsg")) + "\nintClash");
const source = "synthetic-hash", reopen = value => JSON.parse(JSON.stringify(value));
const base = {id: 8, k: 0, key: "m|0|tx", ion: "ion", name: "trace", file: "s1", time: null,
  panel: "P", a: 2.013, b: 3.004, area: -312.3460900012345, below: 400, clamped: 0, height: 45, rt: 2.4, corr: ""};
const line = {bm: "line", bl: [base.a, 1, base.b, 5], snap: {a: "man", b: "man"}, my: {a: 1, b: 5}};
const samples = {
  files: {...base, ...line, org: "unmatched", grp: 2.41, sn: null},
  lr: {...base, ...line, auto: {half: 3, half_auto: true, valley: 0.4, sn_min: 4, split: "drop",
    baseline: "line", noise: 2, sn: 8, end0: 1, end1: 5, b0: 1, b1: 5,
    clamp0: "none", clamp1: "none", area: base.area, below: 400, area_zero: 351}},
  click: {...base, bm: "edges", click: {apex: 2.4, points: 6, area: 150, noise: 1, sn: 3,
    forced: true, refused: ["sn"], params: {min_sn: 4}}},
  hr: {...base, key: "x|0|5", bm: "edges", base: [base.a, 5, base.b, 1]}
};
const metadata = {engine: "test-v1", method: {width: 3}, indices: [1, 7], search: [1, 5],
  noise: {method: "rms", region: [0.1, 0.5]}, unit: "counts x s"};
const init = route => captureAuto(structuredClone(samples[route]), route, source, metadata);
const edit = it => commitEdit(it, {...it, a: 2.2, area: -13.1, below: 42, splits: [2.4],
  bm: "line", bl: [2.2, 42, 3.004, 43], lvl: true, st: 55}, source, {author: "A", reason: "test"});
"""


def check(body):
    subprocess.run(["node", "--input-type=module", "-e", SETUP + body], cwd=WEB, check=True)


def test_restores_all_record_types_after_two_edits_and_reopen():
    check(r"""
for (const [route, fixture] of Object.entries(samples)) {
  const prior = init(route);
  const it = reopen(edit(edit(prior)));
  assert.ok(protectedPeak(it, source));
  assert.equal(it.auto, undefined);
  assert.equal(it.org, fixture.org);
  assert.equal(it.grp, fixture.grp);
  assert.deepEqual(originalOf(it, source), fixture);
  const p = {ints: [it], noise: {ion: [1, 2]}};
  const before = JSON.stringify(p);
  const {record} = restoreAuto(p, it, source, clash);
  assert.equal(JSON.stringify(p), before);
  const {peakHistory, ...restored} = record;
  assert.deepEqual(restored, fixture);
  assert.deepEqual(peakHistory.revisions.map(e => e.action), ["auto", "manual", "manual", "restore"]);
  assert.deepEqual(peakHistory.metadata, metadata);
  assert.equal(peakHistory.revisions[1].details.reason, "test");
  assert.deepEqual(peakHistory.revisions[1].result.splits, [2.4]);
  assert.ok(!Object.hasOwn(peakHistory.revisions[1].result, "peakHistory"));
  const after = JSON.stringify({...p, ints: [record]});
  assert.deepEqual(JSON.parse(before).ints[0], it);
  assert.deepEqual(JSON.parse(after).ints[0], record);
  if (record.bl) record.bl[1] = 90;
  assert.deepEqual(originalOf(record, source), fixture);
  assert.throws(() => { originalOf(record, source).a = 9; }, TypeError);
}
const it = init("lr");
it.auto.area = 1;
metadata.method.width = 42;
assert.equal(originalOf(it, source).auto.area, base.area);
assert.equal(it.peakHistory.metadata.method.width, 3);
assert.throws(() => { originalOf(it, source).my.a = 1; }, TypeError);
""")


def test_incomplete_or_lossy_data_and_trace_arrays_are_never_saved():
    check(r"""
const cycle = {}; cycle.loop = cycle;
for (const invalid of [Infinity, NaN, -0, undefined, [,1], 3n, new Date(), new Float32Array(2), cycle, {x: [1,2]}]) {
  assert.throws(() => captureAuto(samples.lr, "lr", source, {value: invalid}), TypeError);
  assert.throws(() => captureAuto({...samples.lr, extra: invalid}, "lr", source), TypeError);
}
assert.throws(() => captureAuto({...samples.lr, wait: true}, "lr", source));
assert.throws(() => captureAuto({...samples.lr, area: NaN}, "lr", source));
assert.throws(() => captureAuto(init("lr"), "lr", source));
assert.throws(() => captureAuto(samples.lr, "lr", ""));
const it = init("lr");
assert.throws(() => commitEdit(it, {...it, below: Infinity}, source));
assert.throws(() => commitEdit(it, {...it, key: "m|0|other"}, source));
assert.throws(() => commitEdit(it, it, "changed"));
""")


def test_legacy_evidence_and_manual_windows_have_no_original():
    check(r"""
for (const raw of [samples.lr, samples.click, {...base, zero: true}]) {
  const it = reopen(edit(raw));
  assert.equal(originalOf(it, source), null);
  assert.equal(restoreAuto({ints: [it]}, it, source, clash).status, "unavailable");
  assert.ok(protectedPeak(it, source));
  assert.deepEqual(it.peakHistory.legacy, raw);
}
assert.throws(() => captureAuto({...base, zero: true}, "hr", source));
""")


def test_forced_peaks_and_uncommitted_anchor_edits_are_protected():
    check(r"""
const x = init("lr"); x.my.a = 31;
const gate = {...samples.lr, gate: {state: "forced", checks: [{pass: false}]}};
for (const it of [x, edit(init("lr")), init("click"), captureAuto(gate, "lr", source)]) {
  assert.equal(recalculate({ints: [it]}, it, [samples.lr], source, clash).status, "protected");
}
assert.equal(protectedPeak(init("files"), source), false);
""")


def test_restore_checks_source_handles_and_neighbor_constraints():
    check(r"""
const it = edit(init("lr")), neighbor = {...base, id: 44, a: 1, b: 2.1};
const restore = (...others) => restoreAuto({ints: [it, ...others]}, it, source, clash);
assert.equal(restore(neighbor).status, "clash");
assert.equal(restore({...neighbor, b: base.a}).status, "ok");
assert.equal(restore({...neighbor, key: "m|0|ty"}, {...neighbor, key: "m|1|tx", k: 1}).status, "ok");
assert.equal(restoreAuto({ints: [reopen(it)]}, it, source, clash).status, "stale");
assert.equal(restoreAuto({ints: [it]}, it, "changed", clash).status, "unavailable");
assert.equal(originalOf({...it, fol: true}, source), null);
assert.equal(originalOf({...it, k: 1}, source), null);
assert.equal(originalOf({...it, ion: "another"}, source), null);
const corrupt = reopen(it);
corrupt.peakHistory.original.area = null;
assert.equal(originalOf(corrupt, source), null);
it.nm = "New name"; it.fn = {"m|1|tx": "Alternative"};
assert.equal(restore().record.nm, it.nm);
assert.deepEqual(restore().record.fn, it.fn);
""")


def test_recalculation_requires_one_match_and_retains_initial_result():
    check(r"""
const it = init("lr"), p = {ints: [it]}, next = {...samples.lr, id: 27, b: 3.2, area: 74};
const apply = (...matches) => recalculate(p, it, matches, source, clash, {engine: "test-v2"});
assert.equal(apply().status, "missing");
assert.equal(apply(next, next).status, "ambiguous");
assert.equal(apply({...next, key: "m|0|ty"}).status, "review");
assert.equal(apply({...next, area: NaN}).status, "review");
const x = reopen(apply(next).record);
assert.equal(x.id, it.id);
assert.equal(x.area, 74);
assert.equal(x.peakHistory.revisions.at(-1).details.engine, "test-v2");
assert.equal(x.peakHistory.metadata.engine, "test-v1");
assert.equal(protectedPeak(x, source), false);
assert.deepEqual(originalOf(x, source), samples.lr);
assert.equal(restoreAuto({ints: [x]}, x, source, clash).record.area, base.area);
""")


def test_exclusion_covers_original_and_edited_windows_only_on_matching_trace():
    check(r"""
const it = init("lr"), moved = commitEdit(it, {...it, a: 5, b: 6}, source);
const p = reopen({ints: [], intExclusions: [exclusion(moved, source)]});
assert.ok(isExcluded(p, it, source, clash));
assert.ok(isExcluded(p, moved, source, clash));
assert.ok(!isExcluded(p, {...it, key: "m|0|ty"}, source, clash));
assert.ok(!isExcluded(p, it, "another", clash));
assert.equal(recalculate({...p, ints: [it]}, it, [samples.lr], source, clash).status, "excluded");
""")
