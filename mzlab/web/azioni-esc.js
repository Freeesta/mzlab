// @ts-strict
// @ts-check
"use strict";
// ONE Esc for the whole data view. The things Esc can take back register here with a priority; one press runs ONE of them, the most urgent:
// menus and tooltips (10), dialogs (20) keep their own handlers (this file only steps aside), then 30 pending step / measure, 40 playback of the scans,
// 50 full screen of a panel. Lower number = first. The side drawer (barra.js) closes only when this file did nothing (it sees the event as defaultPrevented).
// Also: a dialog that closes leaving the focus on the body or on a hidden control (its opener was an item of a menu that hid itself) gives it to the nearest visible control.
const ESC = (() => {
  /** @type {{ id: string, prio: number, aperto: () => boolean, chiudi: () => void }[]} */
  const voci = [];
  // what owns Esc by itself: context menu, correction menu, small pop-ups, help box, settings, dialogs; the load notice only while the focus is inside it
  // (shell.js closes it only then, and it stays open beside the data: left out of the condition, an open notice would switch Esc off for the whole view)
  const PROPRI = "dialog[open],#ctx:not([hidden]),.corrm:not([hidden]),#subpop:not([hidden]),#helppop:not([hidden]),#uipset,#stmenu,#unopen:not([hidden]):focus-within";
  /** @param {{ id: string, prio: number, aperto: () => boolean, chiudi: () => void }} v */
  function registra(v) {
    const i = voci.findIndex(x => x.id === v.id); if (i >= 0) voci.splice(i, 1);
    voci.push(v); voci.sort((a, b) => a.prio - b.prio);
  }
  /** The entry that the next Esc would run (null: nothing of the registry is open). */
  const prossimo = () => (document.querySelector(PROPRI) || (typeof PALETTE !== "undefined" && PALETTE.isOpen)) ? null : voci.find(v => v.aperto()) || null;
  /** @param {KeyboardEvent} e */
  function premi(e) {
    if (e.key !== "Escape" || e.defaultPrevented || e.isComposing) return;
    const v = prossimo(); if (!v) return;
    e.preventDefault(); v.chiudi();
  }
  if (typeof document !== "undefined") document.addEventListener("keydown", premi, true);
  return { registra, prossimo, premi, voci };
})();
// The focus after a dialog closes: the browser (or the dialog) gives it back to its opener; when that one is hidden or gone (an item of a menu that hid
// itself), the most recent control focused before it that is still visible takes it (the ⋯ button that opened the menu), else the first visible control of
// the opener's nearest visible container, so the keyboard keeps its place instead of starting again from the top of the page.
(() => {
  if (typeof document === "undefined") return;
  const CTL = "button:not([disabled]),[href],input:not([disabled]),select:not([disabled]),textarea:not([disabled]),[tabindex]:not([tabindex='-1'])";
  const seen = (/** @type {Element} */ e) => e.isConnected && e.getClientRects().length > 0 && !e.closest("dialog:not([open])");
  // weak: a control that left the page (a rebuilt panel) must not keep its whole old subtree alive through this list
  /** @type {WeakRef<HTMLElement>[]} */ const hist = [];
  const recent = () => hist.map(r => r.deref()).filter((/** @type {HTMLElement | undefined} */ x) => !!x);
  document.addEventListener("focusin", e => {
    const t = e.target; if (!(t instanceof HTMLElement) || t.closest("dialog")) return;
    const i = hist.findIndex(r => r.deref() === t); if (i >= 0) hist.splice(i, 1); hist.push(new WeakRef(t)); if (hist.length > 8) hist.shift();
  }, true);
  document.addEventListener("close", e => {
    if (!(e.target instanceof HTMLDialogElement)) return;
    setTimeout(() => {
      const a = document.activeElement;
      if ((a && a !== document.body && seen(a)) || document.querySelector("dialog[open]")) return;
      const list = /** @type {HTMLElement[]} */ (recent());
      let f = [...list].reverse().find(seen);
      for (let c = /** @type {Element | null} */ (list[list.length - 1] || null); !f && c && c !== document.body; c = c.parentElement) if (seen(c)) f = c.matches(CTL) ? c : [...c.querySelectorAll(CTL)].find(seen);
      // nothing left: the first control in sight of the active panel
      const sight = (/** @type {Element} */ e) => { const b = e.getBoundingClientRect(), c = document.elementFromPoint(b.left + b.width / 2, b.top + b.height / 2); return !!c && (c === e || e.contains(c)); };
      if (!f) f = [...document.querySelectorAll("[role=main]:not([hidden]) .pnl.act :is(" + CTL + ")")].find(e => seen(e) && sight(e));
      if (f) /** @type {HTMLElement} */ (f).focus({ preventScroll: true });
    }, 0);
  }, true);
})();
// A click on the dark backdrop of a modal dialog closes it, as Esc does: the same `cancel` event goes first, so a dialog that answers its own cancel (a question
// resolved as «no») or refuses it keeps its behaviour. Both the press and the release must be on the backdrop (a text selection dragged out of the box does not close it).
// A dialog the user has typed or ticked something in (a trusted input/change event since it opened), or marked `data-keep`, stays: a stray click must not lose work.
(() => {
  if (typeof document === "undefined") return;
  /** @type {WeakSet<Element>} */ const edited = new WeakSet();
  /** @type {EventTarget | null} */ let downOn = null;
  /** @param {EventTarget | null} t */ const dlgOf = t => t instanceof HTMLDialogElement && t.open && t.matches(":modal") ? t : null;
  /** @param {HTMLDialogElement} d @param {MouseEvent} e */
  const outside = (d, e) => { const r = d.getBoundingClientRect(); return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom; };
  for (const ev of ["input", "change"]) document.addEventListener(ev, e => { if (e.isTrusted && e.target instanceof Element) { const d = e.target.closest("dialog"); if (d) edited.add(d); } }, true);
  document.addEventListener("close", e => { if (e.target instanceof Element) edited.delete(e.target); }, true);
  document.addEventListener("pointerdown", e => { downOn = e.target; }, true);
  document.addEventListener("click", e => {
    const d = dlgOf(e.target); if (!d || e.target !== downOn || !outside(d, e)) return;
    if (edited.has(d) || d.hasAttribute("data-keep")) return;
    if (d.dispatchEvent(new Event("cancel", { cancelable: true }))) d.close();
  });
})();
