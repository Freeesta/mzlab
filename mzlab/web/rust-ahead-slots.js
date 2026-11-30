// @ts-check
// @ts-strict
// The engine side of the index ahead (rust-index-ahead.js): the index of a sample ticked in the «Choose samples» dialog is opened in a slot of a NEUTRAL name while the dialog is open (`open_index`, then the
// attach to its reader), and «Open selected» only gives that slot to the name of the list entry (`rename`: a slot is a number the engine does not name, so no engine change), so `lrOpen` finds the index open
// (`openGate.same`) and `taken` tells it the attach is done too. A refusal (memory) or a failure here leaves the file and the opening does what it always did. `close` frees the slot (untick, X, a failed move).

/**
 * @param {{ ARCH: any, engine: () => any, lrSlot: Map<string, number>, slotOf: (name: string) => number, openGate: { same: (slot: number, f: any) => boolean, mark: (slot: number, f: any) => void, drop: (slot: number) => void },
 *   readerFor: (blob: any, held?: string[]) => any, attachStub: (engine: any, st: any, slot: number) => Promise<void> }} d
 */
export function createAheadSlots({ ARCH, engine, lrSlot, slotOf, openGate, readerFor, attachStub }) {
  const open = /** @type {Map<string, { box: { cur: any, size: number, slice: (a: number, b: number) => any }, held: string[], file: any }>} */ (new Map());
  const attached = /** @type {Set<number>} */ (new Set());                  // slots holding an index with its attach done, while the open gate still knows the index (`lrOpen` skips the second attach: it rebuilds the readers in JS)
  return {
    stats: { opens: 0 },                                                        // the `open_index` calls of `lrOpen`, read by the test hook `natstats`
    /** `lrOpen` finds slot `slot` holding an index (`same`: the open gate knows it): true when its attach is done (opened ahead, or attached by an earlier `lrOpen`), so the attach is skipped */
    taken: (/** @type {number} */ slot, /** @type {boolean} */ same) => { if (!same) { attached.delete(slot); return false; } return attached.has(slot); },
    /** `lrOpen` attached the sample of `slot` */
    done: (/** @type {number} */ slot) => { attached.add(slot); },
    /** opens `file` (`idx/<pre>.mzidx`) in the slot of the neutral name `pre` and attaches the stub `st` to it; throws on a refusal (the caller closes it) */
    async open(/** @type {string} */ pre, /** @type {any} */ st, /** @type {any} */ file) {
      const slot = slotOf(pre), held = ["idx", pre + ".mzidx"], box = { size: file.size, cur: file, slice: (/** @type {number} */ a, /** @type {number} */ b) => box.cur.slice(a, b) };
      await ARCH.lease("idx", held[1]);
      engine().open_index(slot, file.size, readerFor(box, held)); openGate.mark(slot, file); open.set(pre, { box, held, file });
      await attachStub(engine(), st, slot);
      return true;
    },
    /** the slot of `pre` becomes the one of the final name `to` (`file`: the index moved there); false (and the slot is freed) when a new session closed it meanwhile */
    rename(/** @type {string} */ pre, /** @type {string} */ to, /** @type {any} */ file) {
      const a = open.get(pre), slot = lrSlot.get(pre); open.delete(pre); lrSlot.delete(pre);
      if (!a || slot === undefined || !openGate.same(slot, a.file)) { if (slot !== undefined) { engine().close(slot); openGate.drop(slot); attached.delete(slot); } return false; }
      const old = lrSlot.get(to); if (old !== undefined && old !== slot) { engine().close(old); openGate.drop(old); attached.delete(old); }
      lrSlot.set(to, slot); a.held[1] = to + ".mzidx"; a.box.cur = file; openGate.mark(slot, file); attached.add(slot);      // the reader follows the moved file
      return true;
    },
    close(/** @type {string} */ pre) { open.delete(pre); const slot = lrSlot.get(pre); if (slot === undefined) return; lrSlot.delete(pre); engine().close(slot); openGate.drop(slot); attached.delete(slot); },
  };
}
