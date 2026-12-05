// @ts-check
// @ts-strict
// Prefetch for the «Choose samples» dialog (wiff-choose.js): a sample ticked there has its byte ranges copied to OPFS while the dialog is open, to the store name its opening computes
// (`storeOf` with the plan of that one sample), so `putHeld` (rust-nativo.js) finds the copy there, or waits for it through `writing`. Unticking a sample or closing the dialog stops the copy
// and removes what it wrote. The sample and the plan stay the engine's and the opening's: this file only moves work earlier. With `c` (the position of the sample) the index is built ahead
// too, right after the copy (rust-index-ahead.js): the opening adopts it under the final name. A store whose copy ended here is `ready` (its fingerprints looked up ahead too) until this worker
// removes it (untick, X, a failed copy, the sweep): the opening's `putHeld` then neither looks it up again nor scans the stubs for its fingerprints, and its lr_put skips the copy gate.
const TICK = 200;                                         // ms between two progress messages

/**
 * @param {{ ARCH: any, jerr: (k: string) => never, held: (key: string, fn: () => Promise<any>) => Promise<any>, copy: (d: any, blob: Blob, store: string, bump: (n: number) => void, ranges?: number[][]) => Promise<void>,
 *   deps: any, storeOf: (nat: any, x: any) => string, partOf: (nat: any, x: any) => number[][] | undefined, workOf: (nat: any, x: any) => number, missing: (nat: any) => Promise<number>,
 *   ensureRoom: (bytes: number, key: string) => Promise<void>, release: (key: string) => void, stubOf: (name: string) => Promise<any>, ahead?: ReturnType<typeof import("./rust-index-ahead.js").createIndexAhead>, now?: () => number }} d
 */
export function createPrefetch({ ARCH, jerr, held, copy, deps, storeOf, partOf, workOf, missing, ensureRoom, release, stubOf, ahead, now = () => performance.now() }) {
  const holds = /** @type {Map<string, string>} */ (new Map());         // store -> dataset key: kept from the sweep until a stub points to it
  const fresh = /** @type {Map<string, string>} */ (new Map());         // the stores a prefetch wrote (a copy that was already there is never removed)
  const owned = /** @type {Map<string, string[]>} */ (new Map());       // `key#id` -> the ranged stores of that one sample (unticking it removes them)
  const queued = /** @type {Set<string>} */ (new Set());                  // gate names of the requests waiting for a free copy slot (X drops them all)
  const ready = /** @type {Map<string, string>} */ (new Map()), stamp = (/** @type {Blob} */ b) => b.size + ":" + (/** @type {any} */ (b).lastModified || 0), unhold = (/** @type {string} */ st) => { holds.delete(st); ready.delete(st); };      // ready: store -> size and lastModified of the File it was copied from, complete, fingerprints looked up
  const cut = /** @type {Set<string>} */ (new Set()), running = /** @type {Map<string, Promise<void>>} */ (new Map());

  /** @param {{ key: string, sid: number, c?: number, members: { name: string, blob: Blob }[], ranges: Record<string, number[][]>, tag: string }} m @param {(f: number) => void} tell */
  async function prefetch(m, tell) {
    const nat = { key: m.key, members: m.members, ranges: m.ranges, tag: m.tag }, tag = m.key + "#" + m.sid, room = "pf:" + tag, mine = /** @type {string[]} */ ([]);
    cut.delete(tag);
    const work = nat.members.reduce((a, x) => a + workOf(nat, x), 0);
    const withIndex = !!ahead && typeof m.c === "number", share = withIndex ? 0.3 : 1;      // the copy is the first 30 % of the row when the index follows
    if (withIndex) /** @type {NonNullable<typeof ahead>} */ (ahead).begin(m.key, m.sid);      // from the start of the copy: an opening in that phase takes the sample by itself and nothing is built behind it
    let done = 0, last = 0;
    // only the ranged copy of this sample stops when it is unticked: the container is shared by the samples being copied
    const bump = (/** @type {boolean} */ own) => (/** @type {number} */ n) => { if (own && cut.has(tag)) jerr("err.load.cancelled"); done += n; const t = now(); if (t - last > TICK || done >= work) { last = t; tell(share * (work ? Math.min(1, done / work) : 1)); } };
    const job = held(m.key, async () => {
      try {
        await ensureRoom(await missing(nat), room);
        for (const x of nat.members) {
          const store = storeOf(nat, x), had = await ARCH.get("files", store), part = !!partOf(nat, x), isNew = !(had && had.size === x.blob.size) && !deps.writing.has(store);
          await copy(deps, x.blob, store, bump(part), partOf(nat, x));
          holds.set(store, m.key);
          // the fingerprints the opening would look for in the stubs of other samples (a ranged copy takes none): looked up now, while the dialog is open
          if (!deps.taken.has(store) && deps.known) { const o = await deps.known(store, x.blob.size, /** @type {any} */ (x.blob).lastModified || 0); if (o) deps.taken.set(store, o); } ready.set(store, stamp(x.blob));
          if (isNew) { fresh.set(store, m.key); if (part) mine.push(store); }
        }
        owned.set(tag, mine);
        if (withIndex && !cut.has(tag)) await /** @type {NonNullable<typeof ahead>} */ (ahead).build(nat, /** @type {number} */ (m.c), m.sid, f => { if (!cut.has(tag)) tell(share + (1 - share) * f); });      // a build that fails leaves the opening to index as before
      } catch (e) {
        for (const st of mine) { unhold(st); fresh.delete(st); await ARCH.removeHeld("files", st).catch(() => {}); }      // a stopped or refused copy leaves nothing of its own
        throw e;
      } finally { release(room); }
    });
    running.set(tag, job.then(() => {}, () => {}));
    try { await job; } finally { running.delete(tag); if (withIndex) /** @type {NonNullable<typeof ahead>} */ (ahead).abort(tag); }
  }

  /** stops and discards the prefetch of samples `sids` of dataset `key` (all of its samples when null); `end`: the dataset is done with it, the holds go and a copy no stub uses is removed */
  async function unprefetch(/** @type {{ key: string, sids?: number[] | null, end?: boolean }} */ m) {
    const mine = (/** @type {string} */ t) => t.startsWith(m.key + "#");
    const tags = m.sids ? m.sids.map(s => m.key + "#" + s) : [...new Set([...running.keys(), ...owned.keys(), ...(ahead ? ahead.tags(m.key) : [])])].filter(mine);
    for (const t of tags) cut.add(t);
    if (ahead) ahead.cancel(tags);      // a long build is stopped at once, not waited for
    await Promise.all(tags.map(t => running.get(t)));
    if (ahead) await Promise.all(tags.map(t => ahead.drop(t)));
    for (const t of tags) { for (const st of owned.get(t) || []) { unhold(st); if (fresh.delete(st)) await ARCH.removeHeld("files", st).catch(() => {}); } owned.delete(t); cut.delete(t); }      // a store a stub took over (`landed`) is no longer fresh: it stays
    if (!m.end) return;
    const used = new Set();
    for (const e of await ARCH.list("files")) { if (!/\.mzml$/i.test(e.name)) continue; const st = await stubOf(e.name); if (st) st.members.forEach((/** @type {{ store: string }} */ y) => used.add(y.store)); }
    for (const [st, k] of [...holds]) if (k === m.key) { unhold(st); if (fresh.has(st) && !used.has(st)) { fresh.delete(st); await ARCH.removeHeld("files", st).catch(() => {}); } }
  }

  return {
    holds, ahead: /** @type {NonNullable<typeof ahead>} */ (ahead),
    /** the stub of a sample is written (or its opening failed): its stores are no longer the prefetch's, the sweep may free an unused one */
    landed: (/** @type {{ store: string }[]} */ members) => { for (const x of members) { holds.delete(x.store); fresh.delete(x.store); } },      // still `ready`: the other samples of the pair share the .wiff
    /** true when `store` was copied here from a File of the same size and date, completely, and nothing removed it since (`unready`: every removal of a store outside this file says so) */
    ready: (/** @type {string} */ store, /** @type {Blob} */ blob) => ready.get(store) === stamp(blob), unready: (/** @type {string | null} */ store) => { if (store === null) ready.clear(); else ready.delete(store); },
    /**
     * the worker's request: `natprefetch` copies one sample behind the copy gate (`copies.through`, at most 2 at once with the other copies), `natunprefetch` stops and discards
     * @param {any} m @param {{ through: Function, drop: Function }} copies @param {() => string} cancelled @param {(o: any) => void} post
     */
    op: async (m, copies, cancelled, post) => {
      if (m.op === "natunprefetch") {
        const mine = m.sids ? m.sids.map((/** @type {number} */ s) => "pf:" + m.key + "#" + s) : [...queued].filter(n => n.startsWith("pf:" + m.key + "#"));
        for (const n of mine) copies.drop(n, cancelled());
        await unprefetch(m); return { info: "{}" };
      }
      const name = "pf:" + m.key + "#" + m.sid; queued.add(name);
      try {
        return await copies.through(name, 2, -1, () => post({ op: "progress", id: m.id, frac: 0, phase: "read", wait: true }),
          async () => { queued.delete(name); await prefetch(m, frac => post({ op: "progress", id: m.id, frac, phase: "read" })); return { info: "{}" }; });
      } finally { queued.delete(name); }
    },
    prefetch, unprefetch,
  };
}
