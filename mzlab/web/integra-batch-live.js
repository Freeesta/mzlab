// @ts-strict
import { prepareBatch } from "./integra-batch.js";

/** The caller supplies engine-validated descriptors, never raw chromatograms.
 * Missing identity stays invalid. No matching by label, m/z or displayed position.
 * @typedef {Pick<Parameters<typeof prepareBatch>[0], "channel"|"transition"|"unit"|"polarity">} Identity
 * @typedef {{sample: {sha256?: string, gone?: boolean}, identity: Identity|null, tr: number,
 * revision: number, manual: boolean, excluded: boolean, conflict: boolean}} Selection */

/** @param {Selection} row @param {number} file */
function describe(row, file) {
  const { sample, identity, tr, revision, manual, excluded, conflict } = row;
  const hash = sample.sha256;
  const identified = !sample.gone && typeof hash === "string" && /^[a-f0-9]{64}$/i.test(hash);
  const protectedState = [manual, excluded, conflict].every(v => typeof v === "boolean");
  return {
    file, tr, revision, manual, excluded, conflict: !protectedState || conflict,
    fileId: identified ? hash.toLowerCase() : "",
    channel: identity?.channel ?? "",
    transition: identity?.transition ?? "",
    polarity: identity?.polarity ?? "",
    unit: identity?.unit ?? "",
  };
}

/** One selection per sample, source first in the manfollow request. Rebuild
 * selections from live files after the await. The revision includes method,
 * trace and integration edits. Do not retain traces or a removed file.
 * @param {readonly Selection[]} request
 * @param {AbortSignal} [signal] */
export function prepareLiveBatch(request, signal) {
  signal?.throwIfAborted();
  if (!request.length) throw new RangeError("Missing batch source");
  const [source, ...targets] = request.map(describe);
  const owners = new WeakMap(request.map(row => [row.sample, row.sample.sha256]));
  const finish = prepareBatch(source, targets, signal);
  /** @param {Parameters<typeof finish>[0]} replies @param {readonly Selection[]} current */
  return (replies, current) => {
    signal?.throwIfAborted();
    const live = current.map((row, file) => {
      const t = describe(row, file);
      if (!owners.has(row.sample) || owners.get(row.sample) !== row.sample.sha256) t.conflict = true;
      return t;
    });
    const now = live.find(t => t.fileId === source.fileId);
    return finish(replies, now ?? null, live);
  };
}

/** @typedef {{id?:number, q1:number, q3:number|null, ce?:number|null, dwell?:number|null,
 * intensity_unit?:string, polarity?:string}} Transition
 * @typedef {Omit<Selection, "identity"> & {sample:Selection["sample"] & {polarity?:string},
 * transitions:readonly Transition[]}} Candidate */

/** Keep every sibling for duplicate detection, but no measurements or labels.
 * @param {WeakMap<Selection["sample"], Selection["sample"]>} owners
 * @param {Candidate} row */
function capture(owners, {sample, tr, revision, manual, excluded, conflict, transitions}) {
  // Retain neither the live file nor its signal arrays while the worker runs.
  let token = owners.get(sample);
  if (!token || token.sha256 !== sample.sha256 || token.gone !== !!sample.gone) {
    token = {sha256:sample.sha256, gone:!!sample.gone};
    owners.set(sample, token);
  }
  const metadata = JSON.stringify({
    polarity:sample.polarity,
    transitions:transitions.map(({id,q1,q3,ce,dwell,intensity_unit,polarity}) =>
      ({id,q1,q3,ce,dwell,intensity_unit,polarity})),
  }, (_, value) => typeof value === "number" && !Number.isFinite(value) ? "invalid" : value);
  return {sample:token, tr, revision, manual, excluded, conflict, metadata, count:transitions.length};
}

/** @param {ReturnType<typeof capture>[]} rows @param {AbortSignal} [signal] */
async function identify(rows, signal) {
  const files = "[" + rows.map(r => r.metadata).join(",") + "]";
  const response = await fetch("api/mantraces", {method:"POST", signal,
    headers:{"content-type":"application/json"}, body:JSON.stringify({files,batch_identity:true})});
  if (!response.ok) throw new Error("Batch identity lookup failed");
  const reply = await response.json();
  signal?.throwIfAborted();
  if (!Array.isArray(reply)) throw new Error("Invalid identity response");
  let next = 0;
  const selections = rows.map((row, file) => {
    /** @type {Identity|null} */
    let identity = null;
    for (let tr = 0; tr < row.count; tr++) {
      const item = reply[next++];
      if (item?.file !== file || item.tr !== tr) throw new Error("Unexpected identity address");
      if (tr === row.tr) identity = item.identity;
    }
    return {...row, identity};
  });
  if (next !== reply.length) throw new Error("Extra identity response");
  return selections;
}

/** Read the source first and one selected transition per target in manfollow order.
 * Start both requests from the same synchronous snapshot. Only return preview rows.
 * @param {() => readonly Candidate[]} read
 * @param {(signal?:AbortSignal) => Promise<Parameters<ReturnType<typeof prepareLiveBatch>>[0]>} follow
 * @param {AbortSignal} [signal] */
export async function previewLiveBatch(read, follow, signal) {
  signal?.throwIfAborted();
  const owners = new WeakMap();
  const snapshot = () => read().map(row => capture(owners, row));
  const rows = snapshot();
  if (!rows.length) throw new RangeError("Missing batch source");
  const [request, replies] = await Promise.all([identify(rows, signal), follow(signal)]);
  signal?.throwIfAborted();
  const byOwner = new Map(request.map(row => [row.sample, row]));
  const current = snapshot().map(row => {
    const old = byOwner.get(row.sample);
    const same = old && old.metadata === row.metadata && old.tr === row.tr;
    return {...row, identity:same ? old.identity : null};
  });
  return prepareLiveBatch(request, signal)(replies, current);
}
