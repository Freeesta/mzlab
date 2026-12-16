// @ts-check
// The batch descriptor records the acquisition match. Later edits can change
// the window, so keep its current committed bounds separate from that match.
/** @typedef {Record<string,any>} Bag */
const hash = (/** @type {string} */ id) => typeof id === "string" && /^[a-f0-9]{64}$/.test(id);

/** Export the whole selection or fail if an acquisition is no longer identifiable.
 * @param {Bag[]} targets @param {Bag[]} files @param {(it:Bag) => Bag|null} baseOf */
export function batchJson(targets, files, baseOf) {
  const owners = new Map();
  for (const [k,f] of files.entries()) {
    const id = typeof f?.sha256 === "string" && f.sha256.toLowerCase();
    if (hash(id)) owners.set(id, owners.has(id) || f.gone ? null : k);
  }
  if (!targets.length) return null;
  const windows = [];
  for (const it of targets) {
    const {version, sourceId, fileId, revision, origin, channel, transition, polarity, unit, q1, q3} = it.batch;
    const base = baseOf(it), line = base?.line;
    if (version !== 1 || !hash(sourceId) || !hash(fileId) || sourceId === fileId || !Number.isSafeInteger(it.k) || owners.get(fileId) !== it.k ||
        !Number.isSafeInteger(revision) || revision < 0 || !["applied", "shifted"].includes(origin) ||
        !["+", "-"].includes(polarity) || ![transition, unit].every(s => typeof s === "string" && s.trim()) ||
        !Number.isFinite(q1) || q1 <= 0 || !(channel === "SIM" && q3 === null || channel === "MRM" && Number.isFinite(q3) && q3 > 0) ||
        !Number.isFinite(it.a) || !Number.isFinite(it.b) || it.a === it.b || !base ||
        (base.baseline === "line" && (!Array.isArray(line) || line.length !== 4 || !line.every(Number.isFinite)))) return null;
    const splits = it.splits;
    if (splits != null && (!Array.isArray(splits) || !splits.every(Number.isFinite))) return null;
    windows.push({
      batch: {version, sourceId, fileId, revision, origin, channel, transition, polarity, unit, q1, q3},
      currentWindow: {start_min: Math.min(it.a, it.b), end_min: Math.max(it.a, it.b), ...base, ...(splits?.length ? {splits_min:splits} : {})},
    });
  }
  return JSON.stringify({format:"integration-batch/1", windows}, null, 2) + "\n";
}
