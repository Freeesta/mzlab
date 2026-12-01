// The "TP study" template of the Flow start screen is the plan of docs/recipes/tp-study.mzflow.json: the same steps, the same wiring (instance names aside) and the same settings.
const fs = require("fs"), vm = require("vm"), path = require("path"), assert = require("assert");
const eq = (a, b) => assert.strictEqual(JSON.stringify(a), JSON.stringify(b));
const root = path.resolve(__dirname, "..");
const ctx = vm.createContext({});
for (const f of ["registry", "check", "plan", "inputs", "names", "fix", "results", "views-attributio"]) vm.runInContext(fs.readFileSync(path.join(root, "flow/lazy/flow-" + f + ".js"), "utf8"), ctx);
const F = ctx.FLOW;
const reg = F.registry(["steps-1", "steps-attributio-1", "steps-tabui-1", "steps-cli-1"].map(n => JSON.parse(fs.readFileSync(path.join(root, "docs/schemi", n + ".json"), "utf8"))));
const saved = JSON.parse(fs.readFileSync(path.join(root, "docs/recipes/tp-study.mzflow.json"), "utf8"));
const site = F.templatePlan(reg, F.TEMPLATES.find(t => t.id === "tpstudy"));
eq(F.check(F.normalize(F.exportPlan(site)), reg, "native").map(F.problemLine), []);

// each step with what its ports read, named by step id (a file by its type: the input names differ), and its settings
const shape = plan => {
  const type = Object.fromEntries(plan.inputs.map(f => [f.name, f.type]));
  const name = ref => {
    if (ref.startsWith("file:")) return "file:" + type[ref.slice(5)];
    const at = ref.indexOf("."), inst = plan.steps.find(s => s.id === ref.slice(0, at));
    return inst.step.split("@")[0] + ref.slice(at);
  };
  return Object.fromEntries(plan.steps.map(s => [s.step, { in: Object.fromEntries(Object.entries(s.in || {}).map(([k, v]) => [k, [...new Set([].concat(v).map(name))].sort()])), params: s.params || {} }]));
};
// the site base centroids the files first (profile files stay valid), so its index reads that step; the saved plan reads the mzML files as they are
const a = shape(saved), b = shape(site);
delete b["spectra.centroid@1"];
delete a["index.mzidx@1"].in.source; delete b["index.mzidx@1"].in.source;
eq(Object.keys(b).sort(), Object.keys(a).sort());
for (const key of Object.keys(a)) { eq(b[key].in, a[key].in); eq(b[key].params, a[key].params); }
console.log("ok");
