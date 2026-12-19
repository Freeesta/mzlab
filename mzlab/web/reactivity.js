// @ts-check
// Fukui indices of the structure of Draw (docs/agenti/reactivity.md): one lazy worker (reactivity-worker.js) on the site, the native engine in the app; the 3D gate runs first and refuses
// what it cannot take, the geometry is used as the user gave it. A newer request makes the one still running stale (its worker is stopped, its promise answers `stale`),
// `cancel` stops it for good, and the last answers are kept per (geometry, charge, spin, method, version) so the same structure asks the engine once.

/** the method, charge and spin of the three single points: part of the cache key with the geometry and the engine version */
const METHOD = "GFN2-xTB|0|1";
const CACHE_MAX = 16;

/** @typedef {{ ok: true, text: string, cached: boolean } | { ok: false, key: string, params: Record<string, string> } | { stale: true }} Outcome */

/** @type {Map<string, string>} */ const cache = new Map();
let cacheVersion = "";
/** @type {Worker | null} */ let worker = null;
/** @type {{ id: number, done: (o: Outcome) => void } | null} */ let pending = null;
let counter = 0;

/** the module folder next to this script */
const base = () => new URL("./wasm-feat/", import.meta.url).href;

/** the cache key of a request @param {string} molfile @param {boolean} water */
const keyOf = (molfile, water) => `${cacheVersion}|${METHOD}|${water ? "water" : "gas"}|${molfile}`;

/** @param {string} key @param {string} text */
function remember(key, text) {
  cache.delete(key);
  cache.set(key, text);
  while (cache.size > CACHE_MAX) cache.delete(/** @type {string} */ (cache.keys().next().value));
}

function stop() {
  if (worker) { worker.terminate(); worker = null; }
  if (pending) { pending.done({ stale: true }); pending = null; }
}

/** @returns {Worker} */
function start() {
  const w = new Worker(new URL("reactivity-worker.js", import.meta.url), { type: "module" });
  w.onmessage = ev => {
    const m = ev.data;
    if (!pending || pending.id !== m.id) return;       // an answer of a request that is no longer the current one
    const p = pending;
    pending = null;
    if (!m.ok) { p.done({ ok: false, key: m.key, params: m.params || {} }); return; }
    if (m.version !== cacheVersion) { cache.clear(); cacheVersion = m.version; }
    p.done({ ok: true, text: m.text, cached: false });
  };
  w.onerror = () => {
    if (pending) { pending.done({ ok: false, key: "error.featWorker", params: {} }); pending = null; }
    if (worker === w) worker = null;
  };
  return w;
}

/** The answer of the app's engine (`feat/grafo`) to a request body: a failure carries the engine's error key. @param {Record<string, unknown>} body */
async function rpc(body) {
  const host = /Windows/.test(navigator.userAgent) ? "http://mzlab.localhost/" : "mzlab://localhost/";
  const r = await fetch(host + "rpc", { method: "POST", body: JSON.stringify({ op: "feat/grafo", ...body }) });
  const text = await r.text();
  if (r.status !== 200) {
    let j = null;
    try { j = JSON.parse(text); } catch (_) { /* a plain text */ }
    throw { key: (j && j.error_key) || "error.featFailed", params: (j && j.params) || {} };
  }
  return text;
}

/** @param {string} molfile @param {boolean} water */
async function nativeRun(molfile, water) {
  const gate = JSON.parse(await rpc({ kind: "fukui_gate", request: { molfile } }));
  return rpc({ kind: "fukui_fixed", el: gate.el, xyz: gate.xyz, water });
}

/**
 * `fukui-fixed/1` of a 3D molfile, or the key of the refusal (`error.fukui.*`, `error.chem.*`). `stale`: a newer request or `cancel` came first.
 * @param {string} molfile @param {{ water?: boolean }} [opts] @returns {Promise<Outcome>}
 */
export async function fukuiFixed(molfile, opts = {}) {
  const water = !!opts.water;
  stop();
  const hit = cache.get(keyOf(molfile, water));
  if (hit !== undefined) { remember(keyOf(molfile, water), hit); return { ok: true, text: hit, cached: true }; }
  if (/** @type {any} */ (window).MZLAB_DESKTOP) {
    const id = ++counter;
    pending = { id, done: () => {} };
    try {
      const text = await nativeRun(molfile, water);
      if (!pending || pending.id !== id) return { stale: true };
      pending = null;
      remember(keyOf(molfile, water), text);
      return { ok: true, text, cached: false };
    } catch (e_) {
      const e = /** @type {any} */ (e_);
      if (!pending || pending.id !== id) return { stale: true };
      pending = null;
      return { ok: false, key: String(e && e.key || "error.featFailed"), params: e && e.params || {} };
    }
  }
  worker = worker || start();
  const id = ++counter;
  const answer = await new Promise(done => {
    pending = { id, done };
    /** @type {Worker} */ (worker).postMessage({ id, base: base(), molfile, water });
  });
  const o = /** @type {Outcome} */ (answer);
  if ("ok" in o && o.ok) remember(keyOf(molfile, water), o.text);
  return o;
}

/** Stops the running request for good: its promise answers `stale` and its worker ends (the next request starts a new one). */
export function cancelFukui() { stop(); }

/** Forgets the kept answers. */
export function clearFukuiCache() { cache.clear(); }

/** the number of answers kept (for tests) */
export const fukuiCacheSize = () => cache.size;
