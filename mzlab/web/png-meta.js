// @ts-strict
// Metadata for exported images: tEXt chunks (Latin-1) in PNGs, a <metadata> block in SVGs. Loaded on the first image export only,
// by the Dati tab plots (pannelli.js) and by Disegno (draw.js), so the startup scripts stay small.
// The program facts (software, version, commit, DOI, date) come from here; the caller adds what the picture is. Never a file name or path that the picture does not show.
const CRCT = (() => { const t = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; } return t; })();
const crc32 = (/** @type {Uint8Array} */ u) => { let c = 0xffffffff; for (const b of u) c = CRCT[(c ^ b) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
export async function pngWithMeta(/** @type {Blob} */ blob, /** @type {string[][]} */ fields) {
  const src = new Uint8Array(await blob.arrayBuffer()), l1 = (/** @type {unknown} */ t) => Uint8Array.from(String(t).replace(/[\u2013\u2014]/g, "-").replace(/[^\x20-\x7e\xa0-\xff]/g, "?"), c => c.charCodeAt(0));
  const parts = [src.slice(0, 33)];
  fields.forEach(([k, v]) => {
    const kb = l1(k), vb = l1(v), body = new Uint8Array(4 + kb.length + 1 + vb.length);
    body.set([116, 69, 88, 116], 0); body.set(kb, 4); body.set(vb, 5 + kb.length);  // "tEXt" + keyword + 0 + text
    const ch = new Uint8Array(12 + body.length - 4), dv = new DataView(ch.buffer);
    dv.setUint32(0, body.length - 4); ch.set(body, 4); dv.setUint32(ch.length - 4, crc32(body)); parts.push(ch);
  });
  parts.push(src.subarray(33)); return new Blob(parts, { type: "image/png" });
}

/** Software facts of the build, the same in every image: name, version, short commit, DOI (only when it exists) and the address of the code. */
export function softwareFields() {
  const w = /** @type {Record<string, string>} */ (/** @type {unknown} */ (window));
  /** @type {string[][]} */ const f = [["Software", w.APP_NAME || "mzLab"], ["Version", w.MZLAB_VERSION || "?"], ["Commit", (w.MZLAB_COMMIT || "dev").slice(0, 12)]];
  if (w.MZLAB_DOI) f.push(["DOI", w.MZLAB_DOI]);
  f.push(["Source code", "https://github.com/Freeesta/mzlab"], ["Creation Time", new Date().toISOString()]);
  return f;
}
const xe = (/** @type {string} */ t) => t.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
/** The same fields as one SVG `<metadata>` block (Dublin Core style names, plain text). */
export function svgMetadata(/** @type {string[][]} */ fields) {
  return `<metadata>${fields.map(([k, v]) => `<mzlab:${k.toLowerCase().replace(/[^a-z0-9]+/g, "-")} xmlns:mzlab="https://github.com/Freeesta/mzlab">${xe(String(v))}</mzlab:${k.toLowerCase().replace(/[^a-z0-9]+/g, "-")}>`).join("")}</metadata>`;
}
