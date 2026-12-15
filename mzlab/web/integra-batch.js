// @ts-strict
// file/tr are request-local manfollow indices. Stable IDs come from acquisition metadata,
// never retention time. revision covers source, target, method and data changes.
/** @typedef {{fileId:string, channel:string, transition:string, polarity:string, unit:string, revision:number, file:number, tr:number, manual?:boolean, excluded?:boolean, conflict?:boolean}} Target */
/** @typedef {{file:number, tr:number, a:number, b:number, origin:string}} Follow */

/** @template T
 * @param {readonly T[]} rows
 * @param {(row:T) => string} key
 */
function unique(rows, key) {
  const index = /** @type {Map<string, T | null>} */ (new Map());
  for (const row of rows) {
    const id = key(row);
    index.set(id, index.has(id) ? null : row);
  }
  return index;
}

/** @param {Target} t */
const identity = t => JSON.stringify([t.fileId, t.channel, t.transition, t.polarity]);
/** @param {{file:number, tr:number}} t */
const address = t => JSON.stringify([t.file, t.tr]);
/** @param {number} n */
const validIndex = n => Number.isSafeInteger(n) && n >= 0;

/** Keep only scalar metadata. Live records may contain entire traces.
 * @param {Target} t */
function snapshot(t) {
  const { fileId, channel, transition, polarity, unit, revision, file, tr, manual, excluded, conflict } = t;
  return { fileId, channel, transition, polarity, unit, revision, file, tr, manual, excluded, conflict };
}

/** @param {Target} t */
function valid(t) {
  return [t.fileId, t.channel, t.transition, t.polarity, t.unit].every(v => typeof v === "string" && v.trim()) &&
    [t.revision, t.file, t.tr].every(validIndex);
}

/** Multiple transitions may share a file, but a file index and its stable ID
 * must still identify exactly one another within a given snapshot.
 * @param {Target} source
 * @param {readonly Target[]} rows */
function fileConflicts(source, rows) {
  const byIndex = new Map([[source.file, source.fileId]]);
  const byId = new Map([[source.fileId, source.file]]);
  const conflicts = new Set();
  for (const {file, fileId} of rows) {
    const previous = byIndex.get(file);
    if (previous !== undefined && previous !== fileId) {
      conflicts.add(previous);
      conflicts.add(fileId);
    }
    if (byId.has(fileId) && byId.get(fileId) !== file) conflicts.add(fileId);
    byIndex.set(file, fileId);
    byId.set(fileId, file);
  }
  return conflicts;
}

/** Capture the source and destinations before requesting manfollow. Call the returned
 * function with that response and fresh descriptors. Never write to a live record.
 * @param {Target} source
 * @param {readonly Target[]} destinations
 * @param {AbortSignal} [signal] Share the request signal so late replies cannot restore a cancelled preview.
 */
export function prepareBatch(source, destinations, signal) {
  signal?.throwIfAborted();
  const src = snapshot(source), targets = destinations.map(snapshot);
  return (/** @type {readonly Follow[]} */ replies, /** @type {Target | null} */ currentSource,
          /** @type {readonly Target[]} */ current) => {
    signal?.throwIfAborted();
    const stale = !currentSource || !valid(currentSource) || identity(src) !== identity(currentSource) ||
      src.unit !== currentSource.unit || src.revision !== currentSource.revision;
    return previewBatch(src, targets, replies, current, stale ? null : currentSource);
  };
}

/** @param {Target} src
 * @param {readonly Target[]} targets
 * @param {readonly Follow[]} replies
 * @param {readonly Target[]} current
 * @param {Target | null} liveSource */
function previewBatch(src, targets, replies, current, liveSource) {
  const requested = unique(targets, identity), slots = unique(targets, address);
  const live = unique(current, identity), windows = unique(replies, reply => address(reply));
  const liveSlots = unique(current, address);
  // The caller may include the source in the live list. Its identity and slot
  // must then resolve to the same unique acquisition.
  const listed = live.get(identity(src));
  const occupied = liveSource ? liveSlots.get(address(liveSource)) : undefined;
  const ambiguous = listed === null || occupied === null || listed !== occupied ||
    (listed && (listed.unit !== src.unit || listed.revision !== src.revision || listed.excluded || listed.conflict));
  const initial = fileConflicts(src, targets);
  const latest = fileConflicts(liveSource ?? src, current);
  return Object.freeze(targets.map(t => {
    const { fileId, channel, transition, polarity, unit, revision } = t;
    const id = identity(t), slot = address(t), now = live.get(id), w = windows.get(slot);
    const row = { fileId, channel, transition, polarity, unit, revision };
    /** @param {string} status */
    const skip = status => Object.freeze({ ...row, status });
    if (!valid(src) || !valid(t) || src.file === t.file || src.fileId === fileId) return skip("invalid");
    if (!liveSource) return skip("stale");
    if (src.excluded || liveSource.excluded) return skip("excluded");
    if (src.conflict || liveSource.conflict) return skip("conflict");
    // A shared panel and label can match in manfollow despite different acquisitions.
    if (src.channel !== channel || src.transition !== transition || src.polarity !== polarity ||
        src.unit !== unit) return skip("incompatible");
    if (ambiguous || initial.has(src.fileId) || latest.has(src.fileId) || initial.has(fileId) || latest.has(fileId))
      return skip("ambiguous");
    if (!requested.get(id) || !slots.get(slot) || now === null || w === null) return skip("ambiguous");
    if (!now) return skip("missing");
    if (!valid(now)) return skip("invalid");
    if (now.file === liveSource.file || !liveSlots.get(address(now))) return skip("ambiguous");
    if (now.unit !== unit) return skip("incompatible");
    if (now.revision !== revision) return skip("stale");
    if (now.excluded || t.excluded) return skip("excluded");
    if (now.manual || t.manual) return skip("manual");
    if (now.conflict || t.conflict) return skip("conflict");
    if (!w) return skip("missing");
    const { a, b, origin } = w;
    if (origin === "no_peak" || origin === "too_far") return skip(origin);
    if ((origin !== "applied" && origin !== "shifted") || !Number.isFinite(a) || !Number.isFinite(b) || a >= b) return skip("invalid");
    return Object.freeze({ ...row, status: "ready", a, b, origin });
  }));
}
