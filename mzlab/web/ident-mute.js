// Muting peaks of the query in the Libraries tab: a click on the experimental half of the mirror (or the list below it) mutes a peak,
// the search runs again without it, and the muted peaks stay listed with one click to restore them. The set belongs to one spectrum.
const MUTED = /** @type {Set<string>} */ (new Set());
const keyOf = (/** @type {number} */ m) => m.toFixed(4);

/** The peaks of the query that count in the search. */
export const livePeaks = (/** @type {number[][]} */ peaks) => peaks.filter(p => !MUTED.has(keyOf(p[0])));
export const clearMuted = () => MUTED.clear();
/** The muted m/z values, ascending (shown with the result). */
export const mutedList = () => [...MUTED].map(Number).sort((a, b) => a - b);

/** Fills `#idn-mute` under the mirror: the picker of a peak to mute and the chips of the muted ones; `redo()` searches again. */
export function wireMute(/** @type {HTMLElement} */ b, /** @type {any} */ q, /** @type {() => void} */ redo) {
  const box = b.querySelector("#idn-mute"), cv = /** @type {any} */ (b.querySelector("#idn-mir"));
  if (!box || !q) return;
  const live = livePeaks(q.peaks), opts = [...live].sort((a, c) => c[1] - a[1]).slice(0, 40).sort((a, c) => a[0] - c[0]);
  const go = (/** @type {() => void} */ f) => { f(); redo(); };
  box.innerHTML = "";
  const sel = document.createElement("select"), add = document.createElement("button");
  sel.setAttribute("aria-label", I18N.t("bn.idn.muteSel")); add.type = "button"; add.textContent = I18N.t("bn.idn.mute"); add.title = I18N.t("bn.idn.muteTip");
  opts.forEach(p => { const o = document.createElement("option"); o.value = keyOf(p[0]); o.textContent = `${p[0].toFixed(4)}`; sel.appendChild(o); });
  add.disabled = live.length < 2; add.onclick = () => { if (sel.value) go(() => MUTED.add(sel.value)); };
  box.append(sel, add);
  mutedList().forEach(m => { const c = document.createElement("button"); c.type = "button"; c.className = "lnk"; c.textContent = `${m.toFixed(4)} ×`; c.setAttribute("aria-label", I18N.t("bn.idn.unmute", { m: m.toFixed(4) })); c.onclick = () => go(() => MUTED.delete(keyOf(m))); box.appendChild(c); });
  // the pointer: the nearest bar of the experimental half within 6 px
  if (cv && cv._mg) cv.onclick = (/** @type {MouseEvent} */ e) => {
    const g = cv._mg, r = cv.getBoundingClientRect(), x = (e.clientX - r.left) * cv.width / r.width, y = (e.clientY - r.top) * cv.height / r.height;
    if (y > g.mid || live.length < 2) return;
    let best = /** @type {number[] | null} */ (null), d = 6;
    for (const p of live) { const k = Math.abs(g.X(p[0]) - x); if (k <= d) { d = k; best = p; } }
    if (best) { const m = keyOf(best[0]); go(() => MUTED.add(m)); }
  };
}
