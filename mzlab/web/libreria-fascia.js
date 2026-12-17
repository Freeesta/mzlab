// @ts-check
// Stable readout under the mirror: hover shows a peak, a click or Enter pins it, arrows step, Escape clears.
// It only reads the geometry LIB.mirror leaves in `cv._mg`; it never changes a search, a score or an identification.
const t = (/** @type {string} */ k, /** @type {any} */ a) => I18N.t(k, a);

/** Text of the readout for peak `i` of the upper (experimental) or lower (library) half. Pure, for tests. */
export function stripText(/** @type {boolean} */ up, /** @type {number} */ mz, /** @type {number} */ it, /** @type {number | null} */ prec, /** @type {string | null} */ pair) {
  const head = t(up ? "lw.hover.exp" : "lw.hover.lib", { mz: mz.toFixed(4), it: Math.round(it * 100) });
  // precursor minus fragment: a plain difference of two m/z values, not an assigned neutral loss
  const loss = prec != null && prec - mz > 0.5 ? t("lw.strip.pf", { d: (prec - mz).toFixed(4) }) : null;
  return [head, loss, pair].filter(Boolean).join(" · ");
}

/** Wires the strip `box` and the pin marker `pin` to the mirror `cv`; `pairOf(up, i)` returns the existing pair text or null. */
export function wireStrip(/** @type {HTMLCanvasElement} */ cv, /** @type {HTMLElement} */ box, /** @type {HTMLElement} */ pin,
    /** @type {(up: boolean, i: number) => string | null} */ pairOf) {
  /** @type {{ up: boolean, i: number } | null} */ let pinned = null;
  const geo = () => /** @type {any} */ (cv)._mg;
  const show = (/** @type {{ up: boolean, i: number } | null} */ p, /** @type {boolean} */ fixed) => {
    const g = geo();
    if (!p || !g) { box.textContent = t("lw.strip.empty"); pin.hidden = true; return; }
    const s = p.up ? g.q : g.r, prec = (p.up ? g.q.prec : g.r.prec) ?? null;
    box.textContent = (fixed ? t("lw.strip.pinned") + " · " : "") + stripText(p.up, s.mz[p.i], s.it[p.i], prec, pairOf(p.up, p.i));
    pin.hidden = !fixed;
    if (fixed) pin.style.left = Math.round(g.X(s.mz[p.i])) + "px";
  };
  const nearest = (/** @type {PointerEvent} */ e) => {
    const g = geo(); if (!g) return null;
    const b = cv.getBoundingClientRect(), x = e.clientX - b.left, up = e.clientY - b.top < g.mid, s = up ? g.q : g.r;
    let best = -1, bd = 9;
    s.mz.forEach((/** @type {number} */ m, /** @type {number} */ i) => { const d = Math.abs(g.X(m) - x); if (d < bd) { bd = d; best = i; } });
    return best < 0 ? null : { up, i: best };
  };
  cv.tabIndex = 0;
  cv.addEventListener("pointermove", e => { if (!pinned) show(nearest(e), false); });
  cv.addEventListener("pointerleave", () => { if (!pinned) show(null, false); });
  // a tap has no hover: it pins the nearest peak; a second tap on empty space keeps the pin
  cv.addEventListener("click", e => { const p = nearest(/** @type {PointerEvent} */ (e)); if (p) { pinned = p; show(p, true); } });
  cv.addEventListener("keydown", e => {
    const g = geo(); if (!g) return;
    if (e.key === "Escape" && pinned) { pinned = null; show(null, false); e.stopPropagation(); e.preventDefault(); return; }
    const order = (/** @type {boolean} */ up) => Array.from((up ? g.q : g.r).mz.keys()).sort((a, b) => (up ? g.q : g.r).mz[a] - (up ? g.q : g.r).mz[b]);
    const cur = pinned ?? { up: true, i: -1 };
    if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
      const o = order(cur.up); if (!o.length) return;
      const at = o.indexOf(cur.i), k = e.key === "ArrowRight" ? at + 1 : at < 0 ? o.length - 1 : at - 1;
      pinned = { up: cur.up, i: o[Math.max(0, Math.min(o.length - 1, k))] };
    } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
      const up = e.key === "ArrowUp", s = up ? g.q : g.r;
      if (!pinned || up === cur.up || !s.mz.length) return;
      const m = (cur.up ? g.q : g.r).mz[cur.i];
      pinned = { up, i: Array.from(s.mz.keys()).reduce((a, b) => Math.abs(s.mz[b] - m) < Math.abs(s.mz[a] - m) ? b : a) };
    } else if (e.key === "Enter" || e.key === " ") {
      if (!pinned) return;
    } else return;
    e.preventDefault(); show(pinned, true);
  });
  show(null, false);
}
