// @ts-strict
// The provisional TIC of a Thermo .raw while it loads (rust-nativo.js): a free builder of the index pool (idx-worker.js, op "early") opens the dropped files on the `thermo`
// module and reads the MS1 rt/tic of the scan index (`native_early_tic` of the engine) while the engine's worker copies the members to OPFS. The TIC reaches the page as
// `early_tic` of the progress of the rpc that loads the sample at that moment (the copy, then the index), as the scan table of an mzML does (idx-aiuti.js earlyTicInputs).

import { createXicNativo } from "./xic-nativo.js";

/** @param {() => { build: (job: any) => Promise<any>, cancel: (name: string) => void }} pool @param {(m: any) => void} post */
export function createTicNativo(pool, post) {
  const xic = createXicNativo(pool);      // an XIC asked while the sample loads is read from the same dropped files (xic-nativo.js)
  /** @type {Map<string, { id: number, p: any, tic: any, nat: any, done?: Promise<void>, apex?: { rt: number, buf: ArrayBuffer } }>} the samples being loaded: the rpc now loading each, its last progress, the TIC once read, the scan at its apex read with it */
  const by = new Map();
  return {
    /** starts the read for the lr_put `m` of a sample of a .raw (nothing for the other makers: their open reads more than the scan index) */
    start(/** @type {any} */ m) {
      const nat = m.nat; xic.start(m);
      if (!nat || !nat.members.some((/** @type {{ name: string }} */ x) => /\.raw$/i.test(x.name))) return;
      const e = { id: m.id, p: { frac: 0, phase: "read" }, tic: null, nat };
      by.set(m.name, e);
      const show = (/** @type {any} */ t) => {
        if (by.get(m.name) !== e || e.tic || !t || t.rt.length < 2) return;      // loaded again, cancelled, shown already, or not read: the real TIC comes with the index
        e.tic = t;
        post({ ...e.p, op: "progress", id: e.id, early_tic: e.tic });
      };
      const msg = { op: "early", names: nat.members.map((/** @type {{ name: string }} */ x) => x.name), files: nat.members.map((/** @type {{ blob: Blob }} */ x) => x.blob), c: nat.c, centroid: !!nat.centroid };
      // the TIC comes first (a progress of the job), then with the end of the job the scan at its apex, read from the same head
      e.done = pool().build({ name: m.name, msg, onProgress: (/** @type {any} */ p) => show(p.tic) }).then(r => {
        if (!r.ok || !r.stats) return;
        const { scan, ...tic } = r.stats; show(tic);
        // the page asks first the scan at the time of the TIC's first highest point (tic-provvisorio.js apex): kept, it answers at once
        if (scan && by.get(m.name) === e) { let b = 0; for (let i = 1; i < tic.tic.length; i++) if (tic.tic[i] > tic.tic[b]) b = i; e.apex = { rt: tic.rt[b], buf: scan }; }
      }).catch(() => {});                                                                  // a failed read shows nothing early: the real TIC comes with the index
    },
    /** the progress `p` of the rpc `id` that loads `name` now: a TIC read later goes with it */
    tell(/** @type {string} */ name, /** @type {number} */ id, /** @type {any} */ p) { const e = by.get(name); if (e) { e.id = id; e.p = p; } },
    drop: (/** @type {string} */ name) => { by.delete(name); xic.drop(name); },
    xic: xic.ask,
    /** one scan of the sample being loaded, read from the dropped files before the index (`early_scan/1` bytes; null once the sample is loaded, or when it cannot be read) */
    async scan(/** @type {string} */ name, /** @type {{ k?: number, rt?: number }} */ q) {
      const e = by.get(name); if (!e) return null;
      if (q.k == null && e.done) { await e.done; if (e.apex && q.rt === e.apex.rt) return e.apex.buf.slice(0); }
      const r = await pool().build({ name, msg: { op: "earlyscan", names: e.nat.members.map((/** @type {{ name: string }} */ x) => x.name), files: e.nat.members.map((/** @type {{ blob: Blob }} */ x) => x.blob), c: e.nat.c, centroid: !!e.nat.centroid, k: q.k, rt: q.rt } }).catch(() => null);
      return r && r.ok && r.stats && r.stats.buf || null;
    },
    /** the worker's answer to the page's `natscan` (lr.js earlyScan): the bytes, or none */
    async answer(/** @type {any} */ m, /** @type {(msg: any, t: Transferable[]) => void} */ send) {
      const b = await this.scan(m.name, { k: m.k, rt: m.rt });
      send({ id: m.id, op: m.op, n: b ? b.byteLength : 0, info: null, buf: b, len: b ? b.byteLength : 0 }, b ? [b] : []);
    },
  };
}
