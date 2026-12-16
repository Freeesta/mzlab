// @ts-check
import { measureBatch } from "./integra-batch-measure.js";

/** @typedef {Parameters<typeof measureBatch>[0]} Reader
 * @typedef {ReturnType<Reader>} Selection
 * @typedef {Selection["targets"][number]} Input
 * @typedef {Awaited<ReturnType<typeof measureBatch>>} Measurement
 * @typedef {Measurement["rows"][number]["target"]} WindowTarget */

/** Match the exact engine window, not the rounded numbers in the dialog.
 * @param {Input} row @param {WindowTarget} target */
function unchanged(row, target) {
  const p = row.preview;
  return p.status === "ready" && row.manual === false && row.excluded === false &&
    row.conflict === false && !row.sample.gone && row.sample.sha256 === target.fileId &&
    p.fileId === target.fileId && row.revision === target.revision && p.revision === target.revision &&
    p.channel === target.channel && p.transition === target.transition &&
    p.polarity === target.polarity && p.unit === target.unit &&
    row.q1 === target.q1 && row.q3 === target.q3 &&
    p.a === target.a && p.b === target.b && p.origin === target.origin;
}

/** Measure exactly the requested selection and bind confirmation to this
 * preview. The reader must report live protection flags and advance revisions
 * for in-place trace, source-window, integration or method edits. Reordering
 * is safe. A different subset requires a new measurement and confirmation.
 * @param {Reader} read @param {AbortSignal} signal */
export async function prepareBatchPlan(read, signal) {
  signal.throwIfAborted();
  // Compare owners and arrays without holding copies of removed traces.
  const owners = new WeakMap();
  let next = 0;
  /** @param {object} object */
  function token(object) {
    if (!owners.has(object)) owners.set(object, ++next);
    return owners.get(object);
  }
  /** @param {Input} row */
  const binding = row => [token(row.sample), token(row.rt), token(row.y)].join("/");
  const initial = read(), sourceToken = token(initial.source);
  if ("excluded" in initial.source && initial.source.excluded) throw new Error("Excluded batch source");
  const bindings = new Map(initial.targets.map(row => [row.preview.fileId, binding(row)]));
  let first = true;
  const measured = await measureBatch(() => {
    if (!first) return read();
    first = false;
    return initial;
  }, signal);
  signal.throwIfAborted();
  const {sourceId, revision, baseline, rows} = measured;
  let spent = false;

  /** Call synchronously from the explicit confirmation action, immediately
   * before the caller's single undoable operation. No side effects on records.
   * @param {{approved:boolean,fileIds:readonly string[]}} consent */
  function stage(consent) {
    signal.throwIfAborted();
    if (spent || consent?.approved !== true || !Array.isArray(consent.fileIds) ||
        consent.fileIds.length !== rows.length) throw new Error("Batch not confirmed");
    const confirmed = new Set(consent.fileIds);
    if (confirmed.size !== rows.length || rows.some(({target}) => !confirmed.has(target.fileId))) throw new Error("Batch not confirmed");
    spent = true;
    const live = read();
    signal.throwIfAborted();
    const current = new Map(live.targets.map(row => [row.preview.fileId, row]));
    if (token(live.source) !== sourceToken || live.source.gone || live.source.sha256 !== sourceId ||
        ("excluded" in live.source && live.source.excluded) ||
        live.revision !== revision || live.baseline !== baseline || live.targets.length !== rows.length ||
        current.size !== rows.length) throw new Error("Stale batch selection");
    const windows = rows.map(({target}) => {
      const row = current.get(target.fileId);
      if (!row || binding(row) !== bindings.get(target.fileId) || !unchanged(row, target))
        throw new Error("Stale batch target");
      // measureBatch freezes each scalar descriptor separately from display.
      return target;
    });
    signal.throwIfAborted();
    return Object.freeze({sourceId, revision, baseline, windows:Object.freeze(windows)});
  }
  return Object.freeze({measured, stage});
}
