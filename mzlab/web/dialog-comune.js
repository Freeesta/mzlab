// @ts-strict
// @ts-check
"use strict";
// ONE behaviour for every modal dialog and notice: a click outside the box cancels it, a corner X cancels it, Esc cancels it (the browser's own `cancel`).
// A dialog opts out of the outside click with data-keep (it keeps its own rule); data-dirty="1" (unsaved work) asks before an outside click, the X or Esc closes it.
// data-track: typing in a text field of the dialog sets data-dirty by itself; closing clears it. DLG.cancel(d) is the same question for a dialog's own X.
(() => {
  /** @type {EventTarget | null} */
  let down = null;
  const askIt = (/** @type {HTMLDialogElement} */ d) => {
    if (d.dataset.dirty !== "1") return Promise.resolve(true);
    return typeof yesno === "function" ? yesno(I18N.t("dialog.discard")) : Promise.resolve(true);
  };
  let asked = false;                                     // the «cancel» this file sends after its own question is not asked again
  const cancel = async (/** @type {HTMLDialogElement} */ d) => {
    if (!(await askIt(d)) || !d.open) return;
    asked = true; const go = d.dispatchEvent(new Event("cancel", { cancelable: true })); asked = false;
    if (go) d.close();
  };
  const FIELD = (/** @type {EventTarget | null} */ t) => (t instanceof HTMLTextAreaElement || (t instanceof HTMLInputElement && !["search", "checkbox", "radio", "button", "submit", "range", "color", "file"].includes(t.type))) ? t : null;
  addEventListener("input", e => { const f = FIELD(e.target), d = f && f.closest("dialog"); if (d && d.open && d.dataset.track != null) d.dataset.dirty = "1"; }, true);
  addEventListener("close", e => { if (e.target instanceof HTMLDialogElement) delete e.target.dataset.dirty; }, true);
  // Esc on a dialog with unsaved work: the browser's own cancel waits for the question
  addEventListener("cancel", e => { const d = e.target; if (asked || !(d instanceof HTMLDialogElement) || d.dataset.dirty !== "1") return; e.preventDefault(); void cancel(d); }, true);
  addEventListener("pointerdown", e => { down = e.target; }, true);
  addEventListener("click", e => {
    const d = e.target;
    if (!(d instanceof HTMLDialogElement) || !d.open || d.dataset.keep != null || down !== d) return;
    const r = d.getBoundingClientRect();
    if (e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom) return;   // padding of the box, not the backdrop
    void cancel(d);
  }, true);
  /** the corner X every dialog gets once (a dialog with its own close control keeps it) */
  const addX = (/** @type {HTMLDialogElement} */ d) => {
    if (d.dataset.keep != null || d.querySelector("button.x, [data-dlgx], [aria-label=\"Close\"], [title=\"Close\"]")) return;
    // a span, not a <button>: the dialogs' own rules and tests pick their action buttons with `button`
    const b = document.createElement("span");
    b.className = "dlgx"; b.dataset.dlgx = "1"; b.textContent = "\u00d7"; b.title = I18N.t("common.close"); b.setAttribute("aria-label", b.title); b.setAttribute("role", "button"); b.tabIndex = 0;
    b.addEventListener("click", () => void cancel(d));
    b.addEventListener("keydown", e => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); void cancel(d); } });
    d.prepend(b);
  };
  /** @type {any} */ (window).DLG = { cancel };
  new MutationObserver(list => {
    for (const m of list) if (m.target instanceof HTMLDialogElement && m.target.open) addX(m.target);
  }).observe(document.documentElement, { subtree: true, attributes: true, attributeFilter: ["open"] });
})();
