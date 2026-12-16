// @ts-strict
// One shared fetch of wasm-feat/manifest.json per JS context (page or worker): every optional module asks here instead of fetching it again;
// `featModule` starts one of them after checking its bytes.
// A missing manifest (404: the e2e site builds none of the modules) is answered once, quietly, as an empty table; a network error, a server
// error or an unreadable body is not remembered, so the next request fetches again.

/** @type {Promise<Record<string, any>> | null} */ let manifest = null;

/** the parsed manifest, `{}` when it cannot be had @param {URL | string} base the wasm-feat/ folder */
export function featManifest(base) {
  if (!manifest) {
    /** @type {Promise<Record<string, any>>} */ const q = fetch(new URL("manifest.json", base))
      .then(r => (r.ok ? r.json() : r.status === 404 ? {} : Promise.reject(new Error("manifest " + r.status))))
      .catch(() => {
        if (manifest === q) manifest = null;
        return {};
      });
    manifest = q;
  }
  return manifest;
}

/**
 * The module `key` of the manifest, started on its bytes once their SHA-256 is the one written there: `Error(key)` when the manifest lacks it, `Error("sha")` on other bytes.
 * @param {URL} base the wasm-feat/ folder @param {string} key @returns {Promise<any>}
 */
export async function featModule(base, key) {
  const e = (await featManifest(base))[key];
  if (!e) throw new Error(key);
  const bytes = await (await fetch(new URL(e.wasm, base))).arrayBuffer();
  const sha = [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map(x => x.toString(16).padStart(2, "0")).join("");
  if (sha !== e.sha256) throw new Error("sha");
  const mod = await import(new URL(e.js, base).href);
  await mod.default({ module_or_path: bytes });
  return mod;
}
