// @ts-strict
// @ts-check
"use strict";
// ONE behaviour for every modal dialog and notice: a click outside the box cancels it, a corner X cancels it, Esc cancels it (the browser's own `cancel`).
// A dialog opts out of the outside click with data-keep (it keeps its own rule); data-dirty="1" (unsaved work) asks before an outside click or the X closes it.
(() => {
  /** @type {EventTarget | null} */
  let down = null;
  const askIt = (/** @type {HTMLDialogElement} */ d) => {
    if (d.dataset.dirty !== "1") return Promise.resolve(true);
    return typeof yesno === "function" ? yesno(I18N.t("dialog.discard")) : Promise.resolve(true);
  };
  const cancel = async (/** @type {HTMLDialogElement} */ d) => {
    if (!(await askIt(d)) || !d.open) return;
    if (d.dispatchEvent(new Event("cancel", { cancelable: true }))) d.close();
  };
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
  new MutationObserver(list => {
    for (const m of list) if (m.target instanceof HTMLDialogElement && m.target.open) addX(m.target);
  }).observe(document.documentElement, { subtree: true, attributes: true, attributeFilter: ["open"] });
})();
