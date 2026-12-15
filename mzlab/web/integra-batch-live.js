// @ts-strict
import { prepareBatch } from "./integra-batch.js";

/** @typedef {{id?: number, ce?: number|null, dwell?: number|null, q1?: number|null, q3?: number|null, polarity?: string, unit?: string}} Ion */
/** @typedef {{sample: {sha256?: string, gone?: boolean, polarity?: string}, transitions: readonly Ion[], tr: number,
 * revision: number, manual: boolean, excluded: boolean, conflict: boolean}} Selection */

/** Use acquisition metadata only. A trace index, label or retention time cannot
 * disambiguate two channels. Missing Q3 is distinct from an explicit SIM null.
 * @param {Ion} ion */
function channel(ion) {
  const { q1, q3 } = ion;
  if (q1 == null || !Number.isFinite(q1) || q1 <= 0) return "";
  if (q3 === null) return String(q1);
  return q3 != null && Number.isFinite(q3) && q3 > 0 ? q1 + ">" + q3 : "";
}

/** @param {Selection} row @param {number} file */
function describe(row, file) {
  const { sample, transitions, tr, revision, manual, excluded, conflict } = row;
  const ion = transitions[tr];
  const key = ion && channel(ion);
  const sign = sample.polarity === "positive" ? "+" : sample.polarity === "negative" ? "-" : "";
  const polarity = ion?.polarity ?? sign;
  const settings = [ion?.ce, ion?.dwell];
  const known = settings.every(v => v == null || Number.isFinite(v));
  const hash = sample.sha256;
  const identified = !sample.gone && typeof hash === "string" && /^[a-f0-9]{64}$/i.test(hash);
  const protectedState = [manual, excluded, conflict].every(v => typeof v === "boolean");
  // Even a second trace with incomplete polarity is unsafe for index-based replies.
  const duplicate = key && transitions.some((other, i) => i !== tr &&
    (channel(other) === key || (ion.id != null && ion.id === other.id)));
  return {
    file, tr, revision, manual, excluded, conflict: !protectedState || conflict,
    fileId: identified ? hash.toLowerCase() : "",
    channel: ion?.q3 === null ? "SIM" : "MRM",
    transition: key && !duplicate && known ? JSON.stringify([key, ...settings]) : "",
    polarity: (!sign || polarity === sign) && (polarity === "+" || polarity === "-") ? polarity : "",
    unit: typeof ion?.unit === "string" ? ion.unit.trim() : "",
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
