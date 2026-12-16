// @ts-strict
"use strict";
// Tooltips of the «Try example files» rows: the description of an example is in its row's tooltip (role=tooltip, linked by aria-describedby), not in the list.
// Opens on hover and on keyboard focus, and on the info button of a touch screen; stays while the pointer is over it (WCAG 1.4.13); Esc closes it. It sits beside the row
// (right, else left, else above), so it never covers the row or the next one, and always inside the window. No animation.
(() => {
  const box = document.getElementById("demochoice"); if (!box) return;
  const rows = /** @type {HTMLElement[]} */ ([...box.querySelectorAll(".demo-row")]);
  /** @type {HTMLElement | null} */ let on = null; let timer = 0;
  const tipOf = (/** @type {HTMLElement} */ r) => /** @type {HTMLElement} */ (r.querySelector(".demo-tip"));
  function place(/** @type {HTMLElement} */ r, /** @type {HTMLElement} */ t) {
    const a = r.getBoundingClientRect(), w = t.offsetWidth, h = t.offsetHeight, vw = document.documentElement.clientWidth, vh = document.documentElement.clientHeight, g = 8;
    let x = a.right + g, y = a.top + a.height / 2 - h / 2;
    if (x + w > vw - 4) x = a.left - w - g;                               // no room on the right: on the left
    if (x < 4) { x = Math.max(4, Math.min(a.left, vw - w - 4)); y = a.top - h - 4; if (y < 4) y = a.bottom + 4; }      // narrow window: above the row (below when the top has no room)
    t.style.left = Math.round(x) + "px"; t.style.top = Math.round(Math.max(4, Math.min(y, vh - h - 4))) + "px";
  }
  function hide() { clearTimeout(timer); if (on) tipOf(on).hidden = true; on = null; }
  function show(/** @type {HTMLElement} */ r) {
    clearTimeout(timer); if (on && on !== r) tipOf(on).hidden = true;
    on = r; const t = tipOf(r); t.hidden = false; place(r, t);
  }
  const later = () => { clearTimeout(timer); timer = window.setTimeout(hide, 200); };      // the pointer may cross the gap to the tooltip
  rows.forEach(r => {
    r.addEventListener("pointerenter", e => { if (e.pointerType === "mouse") show(r); });
    r.addEventListener("pointerleave", e => { if (e.pointerType === "mouse") later(); });
    r.addEventListener("focusin", e => { if (/** @type {HTMLElement} */ (e.target).matches(":focus-visible")) show(r); });
    r.addEventListener("focusout", e => { if (!r.contains(/** @type {Node | null} */ (e.relatedTarget))) later(); });
    r.querySelector(".demo-i")?.addEventListener("click", () => { if (on === r) hide(); else show(r); });
  });
  document.addEventListener("keydown", e => { if (e.key === "Escape" && on) { hide(); e.stopPropagation(); } }, true);
  document.addEventListener("pointerdown", e => { if (on && !on.contains(/** @type {Node} */ (e.target))) hide(); }, true);
  box.addEventListener("scroll", hide, true);
  new MutationObserver(() => { if (box.hidden) hide(); }).observe(box, { attributes: true, attributeFilter: ["hidden"] });
})();
