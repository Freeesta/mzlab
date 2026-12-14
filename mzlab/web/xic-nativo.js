// @ts-strict
// The XIC of a sample of a maker's file while it loads (docs/agenti/xic-before-index.md): a worker beside the index pool (idx-worker.js, op "xic"; `side`: it does not wait for a free builder) opens the dropped
// files with the reader and sums the window scan by scan (`NativeXic` of the engine, `readerxic` in Rust), a range at a time, while another builder writes the .mzidx.
// The engine's worker answers op "natxic" with what has been read so far, a prefix of the whole trace: [state, scans read, scans, then n, rt(n), y(n) per window] as doubles, the bytes
// the app's `natxic` answers; null once the sample is no longer loading (its index answers from then on).

/** @typedef {{ name: string, job: string, points: Float64Array | null, error: string, done: boolean, used: number }} Job one question: its pool job, the points so far */
/** Questions kept at once, running or answered: the one asked longest ago goes when one more arrives. */
const KEPT = 8;

/** @param {() => { build: (job: any) => Promise<any>, cancel: (name: string) => void }} pool */
export function createXicNativo(pool) {
  /** @type {Map<string, any>} the samples being loaded: name -> the `nat` of their lr_put */
  const nats = new Map();
  /** @type {Map<string, Job>} */
  const jobs = new Map();
  let tick = 0;
  const stop = (/** @type {string} */ k) => { const j = jobs.get(k); if (!j) return; jobs.delete(k); if (!j.done) pool().cancel(j.job); };
  return {
    /** the lr_put `m` of a sample of a maker's file: its members can be read from now on */
    start(/** @type {any} */ m) { if (m.nat) nats.set(m.name, m.nat); },
    /** the sample is indexed, removed or loaded again: its questions end */
    drop(/** @type {string} */ name) { nats.delete(name); for (const [k, j] of [...jobs]) if (j.name === name) stop(k); },
    /** the traces of the question `m` = { name, windows: [[mz, tol], ...], level, pol } as far as they are read (every window in one pass); null when `name` is not loading */
    ask(/** @type {any} */ m) {
      const k = `${m.name}|${m.windows.join(";")}|${m.level}|${m.pol | 0}`;
      let j = jobs.get(k);
      if (!j) {
        const nat = nats.get(m.name);
        if (!nat) return null;
        if (jobs.size >= KEPT) stop([...jobs].sort((a, b) => a[1].used - b[1].used)[0][0]);
        /** @type {Job} */ const mine = { name: m.name, job: "xic~" + k, points: null, error: "", done: false, used: 0 };
        j = mine;
        jobs.set(k, mine);
        const msg = { op: "xic", names: nat.members.map((/** @type {{ name: string }} */ x) => x.name), files: nat.members.map((/** @type {{ blob: Blob }} */ x) => x.blob), c: nat.c, centroid: !!nat.centroid, windows: m.windows.flat().map(Number), level: m.level | 0, pol: m.pol | 0 };
        pool().build({ name: mine.job, msg, side: true, onProgress: (/** @type {any} */ p) => { if (p.points) mine.points = p.points; } }).then(r => {
          mine.done = true;
          if (r.ok && r.stats && r.stats.points) mine.points = r.stats.points;
          else if (r.reason !== "cancelled") mine.error = /^\{/.test(r.text || "") ? r.text : JSON.stringify({ error_key: "err.engine.indexWhy", params: { detail: String(r.text || r.reason).slice(0, 200) } });
        });
      }
      j.used = ++tick;
      if (j.error) throw j.error;
      return j.points ? j.points.slice() : Float64Array.from([0, 0, 0, ...m.windows.map(() => 0)]);
    },
  };
}
