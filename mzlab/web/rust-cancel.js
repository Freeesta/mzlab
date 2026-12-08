// @ts-strict
// Cancel of ONE job of the Rust worker (rust-bridge.js). The worker is replaced, but only the request of the job (`dest` = its output file) ends as
// cancelled: the opens of the slots (respawn() redoes them) and the other jobs end as dead, as a restart always did; the plain reads that shared the
// worker are asked again of the new one under the same id, so a Cancel never fails a file load or a chart.
export function cancelJob(/** @type {any} */ w, /** @type {string} */ dest, /** @type {{ pending: Map<number, any>, api: any, respawn: () => void, current: () => any, drop: () => void }} */ h) {
  const redo = [];
  for (const [id, p] of h.pending) {
    if (p.worker !== w) continue;
    const m = p.msg || {};
    if (m.dest || m.op === "open" || m.op === "idxopen") { h.pending.delete(id); p.res(m.dest === dest ? { dead: true, cancelled: true } : { dead: true }); }
    else redo.push(id);
  }
  w.terminate(); h.drop();
  if (h.api.disabled) { for (const id of redo) { const p = h.pending.get(id); h.pending.delete(id); p.res({ dead: true }); } return; }
  h.respawn();
  const nw = h.current();
  for (const id of redo) { const p = h.pending.get(id); p.worker = nw; nw.send({ ...p.msg, id }); }
}
