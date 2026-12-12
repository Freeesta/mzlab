// The RT groups of the feature table view (flow/lazy/flow-groups.js without the DOM): rows linked by companion_of form a group (chains and loops end), a row alone has none.
const fs = require("fs"), vm = require("vm"), path = require("path"), assert = require("assert");
const ctx = vm.createContext({});
ctx.FLOW = {};
ctx.globalThis = ctx;
vm.runInContext(fs.readFileSync(path.resolve(__dirname, "../flow/lazy/flow-groups.js"), "utf8"), ctx);
const F = ctx.FLOW;
assert.strictEqual(F.rtGroups({}), null);
// 1 <- 2 <- 3 (a chain), 4 alone, 5 <-> 6 (a loop), 7 names a row that is not in the table
const g = F.rtGroups({ id: [1, 2, 3, 4, 5, 6, 7], companion_of: [null, 1, 2, null, 6, 5, 99] });
assert.deepStrictEqual([1, 2, 3].map(i => g.get(i)), [1, 1, 1]);
assert.strictEqual(g.has(4), false);
assert.strictEqual(g.get(5), g.get(6));
assert.strictEqual(g.has(7), false);
const cell = F.groupHooks().extraCols[0];
assert.strictEqual(cell.text({ grp: null }), "");
assert.strictEqual(cell.text({ grp: 3, ghead: false }), "↳ G3");
assert.ok(cell.sort({ grp: 2, ghead: true }) < cell.sort({ grp: 2, ghead: false }) && cell.sort({ grp: 2, ghead: false }) < cell.sort({ grp: 3, ghead: true }));
console.log("ok");
