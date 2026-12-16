// @ts-check
// The «Find in installed libraries» command of the library worker, loaded when it is first asked: one Finder (mzlab-lib-wasm) over the installed libraries and one `lib-find/1`
// text back (mzlab_lib::find, also `mzlab-cli lib find`). Only names, formulas, InChIKeys and precursor m/z are read, never peaks. `h` holds the worker's own helpers.

/** @param {any} m the message (request, ids) @param {any} h the worker's helpers */
export async function runFind(m, h) {
  const { wIds, byId } = await h.selection(m);
  const w = await h.wasm(); if (!w) throw h.needWasm();
  const f = new w.Finder();
  try {
    for (const id of wIds) f.addLib(byId.get(id).name, await h.wlib(id));
    return { text: f.find(m.request) };
  } finally { f.free(); }
}
