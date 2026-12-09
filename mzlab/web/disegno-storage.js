// @ts-strict
// @ts-noany
// Ketcher's frame gets a localStorage that never throws. Ketcher saves its settings with no try/catch, so a full or blocked storage
// (QuotaExceededError) would stop its start: blank canvas and an English error. The vendor page is not edited: this module wraps the
// frame's Storage methods from the parent as soon as the Ketcher document exists, before its deferred bundle runs. What could not be saved lives in memory.
// The same moment installs the focus guard (disegno-tablet.js): at the frame's load event Ketcher may already have focused its clipboard textarea (a policy violation).
import { guardFocus } from "./disegno-tablet.js";
const FRAME_PAGE = "ketcher/index.html";
const done = new WeakSet();
let iv = /** @type {number | undefined} */ (undefined);

/** @param {any} w the frame window; the guard itself is in first-paint.js (a direct #/draw address starts the frame there) */
function guard(w) { const g = /** @type {any} */ (window).MZLAB_STORAGE_GUARD; if (g) g(w); }

/** Polls (4 ms) for the Ketcher document of the frame and guards it once; stops when the editor exists or after 90 s. A new call replaces the poller. */
export function guardStorage() {
  const fr = /** @type {HTMLIFrameElement | null} */ (document.getElementById("kframe"));
  if (!fr) return;
  clearInterval(iv);                                  // «Try again» calls this again: one poller at a time
  const t0 = Date.now(); iv = setInterval(() => {
    try {
      const w = /** @type {any} */ (fr.contentWindow);
      if (w && w.ketcher) { clearInterval(iv); return; }
      if (w && w.location.href.includes(FRAME_PAGE) && w.document && !done.has(w.document)) { done.add(w.document); guard(w); guardFocus(w.document); }
    } catch (_) { /* frame being replaced: next tick */ }
    if (Date.now() - t0 > 90000) clearInterval(iv);
  }, 4);
}
guardStorage();
