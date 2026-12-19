// Checks the parameter row of mzlab/web/ricerca-frammento.js: it hands the student the query with the tolerance and the share written out (the engine reads them in the text), prints one JSON object. See tests/test_ricerca_frammento.py.
const vm = require("vm"), fs = require("fs"), path = require("path");
const opened = [];
const row = { precursor_mz: 301.1, rt: 5.2, rel_min: 40, mixed: false, hits: [{ kind: "frag", target: 91.0542, mz: 91.0541, error_ppm: -1.1, rel: 40 }] };
const ans = { rows: [row], tolerance: { value: 10, unit: "ppm" }, min_rel: 7, summary: { n_mixed: 0, matched_rt: [5.2] } };
const ctx = {
  window: { PALETTE: { open() {} } }, console, Event: class { constructor(t) { this.type = t; } },
  document: { querySelector: () => ({ set value(v) { opened.push(v); }, dispatchEvent() {}, setSelectionRange() {} }) },
  I18N: { t: k => k }, EH: s => String(s), E: { files: [{ k: "a", name: "a.mzML", kind: "full" }] }, scanFiles: f => f,
  RICMARCHE: { set() {} }, ricHasScans: () => false, fetch: async () => ({ ok: true, json: async () => ans }),
};
ctx.PALETTE = ctx.window.PALETTE;
vm.createContext(ctx);
vm.runInContext(fs.readFileSync(path.join(__dirname, "../mzlab/web/ricerca-frammento.js"), "utf8") + "\nthis.RICFRAG = RICFRAG;", ctx);
(async () => {
  const out = {};
  for (const q of ["frag 91.0542 65.0386", "frag 91.0542 tol 2ppm min 20 nl 43.99"]) {
    const g = await ctx.RICFRAG.groups(q);
    const params = g[0].rows.find(r => r.html.includes("pal.frag.params"));
    params.run();
  }
  out.opened = opened;
  console.log(JSON.stringify(out));
})();
