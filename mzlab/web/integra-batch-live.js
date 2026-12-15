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
