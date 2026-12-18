// @ts-check
// The Libraries tab's search, loaded by the library worker when it is first asked: one MatchSet (mzlab-lib-wasm) over the libraries that are on and one `libmatch/1`
// text back (mzlab_lib::libmatch_req, also `mzlab-cli spectrum match`). It is opened for the search and freed after it. `h` holds the worker's own helpers.

/** @param {any} m the message (peaks, prec, pol, tol, frag, top, ids, rt, chrom, mode) @param {any} h the worker's helpers */
export async function runMatch(m, h) {
  const { ids, wIds, pending, byId } = await h.selection(m);
  if (!wIds.length && !pending) return { text: "", libs: 0 };
  const w = await h.wasm(); if (!w) throw h.needWasm();
  /** @type {Blob[]} */ const blobs = []; for (const id of wIds) blobs.push(await h.mzlibBlob(id));
  const readers = blobs.map((b, k) => (h.CARTELLA.isFolderId(wIds[k]) ? h.FOLD.dir.reader(b) : h.blobReader(b)));
  const set = w.MatchSet.open(readers, Float64Array.from(blobs, b => b.size), w.total_cache_budget(h.smallDevice()) / Math.max(1, wIds.length)), [mz, it] = h.arrays(m.peaks);
  try {
    const text = set.matchText(JSON.stringify({ prec: m.prec, pol: m.pol, mz: [...mz], it: [...it], tol: m.tol.v, tol_unit: h.ppmOf(m.tol) ? "ppm" : "da", frag_da: m.frag, top: m.top || 15, rt: typeof m.rt === "number" ? m.rt : null, chrom: m.chrom || "", mode: m.mode === "analog" ? "analog" : "exact", adduct: m.adduct || undefined, names: wIds.map((/** @type {string} */ id) => byId.get(id).name) }));
    return { text, libs: ids.length, ids: wIds };    // `ids` in the order of the document's `libraries`: the page matches a library by id, not by its name
  } finally { set.free(); }
}
