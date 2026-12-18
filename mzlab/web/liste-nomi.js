// @ts-strict
"use strict";
// Names of the contaminant lists for the formula dialog (asks the index of liste.js): suggestions while typing and the exact-name lookup.
const LISTENOMI = (() => {
  // Names for the formula dialog: one entry per contaminant (name, neutral formula, preferred adduct) of the active lists.
  // A name is only a way to fill the formula: a scored candidate input, never an identification.
  const fold = (/** @type {string} */ t) => String(t).normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  const adRank = (/** @type {string} */ a) => { const i = ["[M+H]+", "[M-H]-", "[M]+", "[M]-"].indexOf(a); return i < 0 ? 9 : i; };
  // A repeat count written as a suffix («C2H4Ox1») is read by the engine (api/formula answers the plain formula): asked once per distinct text, never expanded here.
  // Until the answer arrives the entry keeps the text as written; the lists are rebuilt when it does.
  /** @type {Map<string, string>} */ const PLAIN = new Map();
  /** @type {Promise<void> | null} */ let asking = null;
  const REPEAT = /x\d+$/;
  const plainFormula = (/** @type {string} */ f) => PLAIN.get(f) ?? f;
  /** Asks the engine for the plain form of every formula of the lists that carries a repeat count. */
  function prime() {
    if (asking) return asking;
    const idx = LISTE.ensure(); if (!idx) return Promise.resolve();
    const todo = [...new Set([...idx.pos, ...idx.neg].map((/** @type {Bag} */ x) => x.formula).filter((/** @type {string} */ f) => f && REPEAT.test(f) && !PLAIN.has(f)))];
    if (!todo.length) return Promise.resolve();
    asking = Promise.all(todo.map(f => fetch("api/formula?f=" + encodeURIComponent(f)).then(r => r.json()).then((/** @type {Bag} */ j) => { if (j.formula) PLAIN.set(f, j.formula); }, () => {}))).then(() => { asking = null; NAMES = { idx: null, rows: [] }; });
    return asking;
  }
  // «dibutilftalato (DBP)»: the name before the bracket and the text inside it, each one a way to write the same entry
  const parts = (/** @type {string} */ n) => { const m = n.match(/^(.+?)\s*\(([^()]+)\)\s*$/); return m ? [fold(m[1]), fold(m[2])] : []; };
  let NAMES = /** @type {{ idx: any, rows: Bag[] }} */ ({ idx: null, rows: [] });
  function nameRows() {
    const idx = LISTE.ensure(); if (!idx) return [];
    prime();
    if (NAMES.idx === idx) return NAMES.rows;
    const /** @type {Map<string, Bag>} */ by = new Map();
    [...idx.pos, ...idx.neg].forEach((/** @type {Bag} */ x) => {
      if (!x.formula || !x.name) return;
      const f = plainFormula(x.formula), k = x.name + "|" + f, old = by.get(k);
      if (!old || adRank(x.adduct) < adRank(old.adduct)) by.set(k, { name: x.name, formula: f, adduct: x.adduct || "", key: fold(x.name), parts: parts(x.name) });
    });
    NAMES = { idx, rows: [...by.values()] };
    return NAMES.rows;
  }
  /** Entries whose name holds every word of the text (case and accents ignored), names that start with it first. [] while the lists load. */
  function suggest(/** @type {string} */ q, max = 8) {
    const w = fold(q).split(/\s+/).filter(Boolean); if (!w.length) return [];
    const q1 = w.join(" ");
    return nameRows().filter((/** @type {Bag} */ r) => w.every(t => r.key.includes(t)))
      .map((/** @type {Bag} */ r) => ({ r, k: r.key.startsWith(q1) ? 0 : r.key.includes(" " + q1) ? 1 : 2 })).sort((a, b) => a.k - b.k || a.r.key.length - b.r.key.length).slice(0, max).map(o => o.r);
  }
  /** The text of the dialog as a name (optionally followed by an adduct): {formula, adduct} when ONE entry has exactly that name, else null.
   *  The name of an entry matches; then either part of a
 *  name with a bracket («dibutylphthalate», «DBP»). */
  function byName(/** @type {string} */ text) {
    const m = String(text).match(/^\s*(.*?)\s*(\[.*\].*)?$/); if (!m || !m[1]) return null;
    const k = fold(m[1]), by = (/** @type {(r: Bag) => boolean} */ ok) => nameRows().filter(ok);
    let hit = by(r => r.key === k); if (!hit.length) hit = by(r => r.parts.includes(k));
    return hit.length === 1 ? { formula: hit[0].formula, adduct: (m[2] || hit[0].adduct || "").trim() } : null;
  }
  /** Resolves when the lists are loaded and the formulas with a repeat count are read. */
  const ready = () => LISTE.ready().then(prime);
  return { suggest, byName, ready };
})();
