// The class columns of the feature table view (flow/lazy/flow-kin-cols.js without the DOM): one set per condition, a number that is not there (NaN) shows empty and never 0, a table without the block has no column; the best class of a row for the map markers.
const fs = require("fs"), vm = require("vm"), path = require("path"), assert = require("assert");
const ctx = vm.createContext({});
ctx.FLOW = {};
ctx.globalThis = ctx;
vm.runInContext(fs.readFileSync(path.resolve(__dirname, "../flow/lazy/flow-kin-cols.js"), "utf8"), ctx);
const F = ctx.FLOW;
assert.strictEqual(F.kineticCols({ meta: {} }).length, 0);
const data = {
  meta: { kinetic: { conditions: ["A", "B"], classes: ["bell", "rising", "decreasing", "background"] } },
  id: [7, 9],
  kin_class: [0, 3, 1, 2], kin_max_t0: [5, NaN, 2, 8], kin_max_blank: [1, 1, 1, 1], kin_treated_dark: [1, 1, 1, 1], kin_t_max: [10, NaN, 20, 30], kin_t_half: [NaN, NaN, 4.56789, 6],
};
const cols = F.kineticCols(data), by = k => cols.find(c => c.key === k);
assert.strictEqual(cols.length, 12);
assert.strictEqual(by("kin0_class").label, "Class (A)");
assert.deepStrictEqual([7, 9].map(id => by("kin0_class").cell({ id })), ["bell", "rising"]);
assert.deepStrictEqual([7, 9].map(id => by("kin1_class").cell({ id })), ["background", "decreasing"]);
assert.deepStrictEqual([7, 9].map(id => by("kin0_t_half").cell({ id })), ["", "4.568"]);
assert.strictEqual(by("kin1_t_half").cell({ id: 7 }), "");
assert.strictEqual(by("kin1_t_half").cell({ id: 9 }), "6");
assert.strictEqual(by("kin1_max_t0").cell({ id: 7 }), "");
assert.strictEqual(by("kin1_max_t0").sort({ id: 7 }), -1);
assert.strictEqual(by("kin0_max_t0").cell({ id: 7 }), "5");
assert.strictEqual(by("kin0_class").cell({ id: 99 }), "");
// the class of the row for the map markers: the best of its conditions (bell < rising < decreasing < background), and the time-0 files of the sample list
assert.strictEqual(F.kineticOf({ meta: {} }, null, []), null);
const k = F.kineticOf(data, [{ kind: "t0" }, { kind: "sample" }, { kind: "t0" }], ["a", "b", "c"]);
assert.deepStrictEqual([7, 9, 99].map(id => k.cls(id)), ["bell", "rising", ""]);
assert.strictEqual(k.ref, "a, c");
assert.strictEqual(F.kineticOf(data, null, ["a"]).ref, "");
console.log("ok");
