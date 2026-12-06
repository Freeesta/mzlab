// @ts-strict
// Edge scroll while a panel is dragged by its grip (lazy, loaded by arrange.js at pointer-down): near the top / bottom of the scroller the page scrolls so a panel can be dropped past the visible part of a long stack.
// Classic script; FRAME (frame.js) is the only clock. The pointer drag itself stays in arrange.js.
/**
 * Edge scroll while the panel `el` is held: a pointer within ARR_EDGE px of the top / bottom of the scroller scrolls it, faster toward the edge, one step per frame (FRAME, no timers).
 * Reduced motion: a fixed step per frame, never smooth. The limit is the scroll range at pick-up (the floating panel would otherwise grow the page without end).
 * `at(ev)` on each pointer move places `el` under the pointer plus what the page scrolled since pick-up; after each scroll step `el` follows again and `upd(ev)` finds the
 * drop place again (the pointer may be at rest). `stop()` on drop / Esc.
 */
const ARR_EDGE = 48, ARR_EDGE_MAX = 22, ARR_EDGE_CALM = 16;
function arrEdgeScroll(/** @type {HTMLElement} */ el0, /** @type {number} */ sx, /** @type {number} */ sy, /** @type {(ev: PointerEvent) => void} */ upd) {
  /** @type {any} */ let sc = /** @type {any} */ (Q("#dpanels")).parentElement;
  while (sc && sc !== document.body && !(/(auto|scroll)/.test(getComputedStyle(sc).overflowY) && sc.scrollHeight > sc.clientHeight)) sc = sc.parentElement;
  const win = !sc || sc === document.body, el = win ? /** @type {HTMLElement} */ (document.scrollingElement || document.documentElement) : sc;
  const max = el.scrollHeight - (win ? innerHeight : el.clientHeight);
  /** @type {PointerEvent | null} */ let last = null; let id = 0, rolled = 0;
  const follow = () => { if (last) el0.style.transform = `translate(${last.clientX - sx}px,${last.clientY - sy + rolled}px)`; };
  const step = () => {
    if (!last) return 0;
    const y = last.clientY, r = win ? { top: 0, bottom: innerHeight } : el.getBoundingClientRect(), dt = y - r.top, db = r.bottom - y;
    const near = Math.min(dt, db), dir = dt <= db ? -1 : 1;
    if (near >= ARR_EDGE) return 0;
    const v = FRAME.calm() ? ARR_EDGE_CALM : Math.ceil(ARR_EDGE_MAX * (ARR_EDGE - Math.max(0, near)) / ARR_EDGE);
    return Math.max(0, Math.min(max, el.scrollTop + dir * v)) - el.scrollTop;
  };
  const tick = () => {
    id = 0; const dy = step(); if (!dy || !last) return;
    el.scrollTo({ top: el.scrollTop + dy, behavior: "instant" });
    rolled += dy; follow(); upd(last); id = FRAME.next(tick);
  };
  return {
    at(/** @type {PointerEvent} */ ev) { last = ev; follow(); if (!id && step()) id = FRAME.next(tick); },
    stop() { last = null; FRAME.cancel(id); id = 0; }
  };
}
window.ARREDGE = arrEdgeScroll;
