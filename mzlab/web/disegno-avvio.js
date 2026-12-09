// @ts-check
// Drawing, failed editor load: tells at once that the frame will never become Ketcher, so that draw.js need not wait its 60 s.
// Signs: a page that is not Ketcher's (404, offline), a script of it answered with an error or did not load, or one that threw while it ran (EvalError,
// SyntaxError, ReferenceError: no editor follows). Any other error may be one Ketcher survives; the rest waits for the 60 s of draw.js.

const FATAL = /^(EvalError|SyntaxError|ReferenceError)$/;

/** Looks at the frame now and listens to its window for scripts added later; returns the function that stops listening. `fail` may be called more than once.
 * A frame still on about:blank (just started) is looked at every 50 ms: a script that throws runs before the frame's `load`, so the listener must be in by then.
 * With `renew` the frame's present document is the one about to be replaced (its address was just set): it is not looked at.
 * @param {HTMLIFrameElement} fr @param {() => void} fail @param {boolean=} renew @returns {() => void} */
export function watchLoad(fr, fail, renew) {
  let hooked = /** @type {Document | null} */ (renew ? fr.contentDocument : null), timer = /** @type {any} */ (0), off = () => {};
  const stop = () => { clearInterval(timer); off(); delete fr.dataset.watching; };
  const on = (/** @type {Event} */ e) => {
    const err = /** @type {any} */ (e).error;
    if (/** @type {Element} */ (e.target).tagName === "SCRIPT" || (err && FATAL.test(err.name))) fail();
  };
  const look = () => {
    try {
      const w = /** @type {any} */ (fr.contentWindow), d = /** @type {Document} */ (fr.contentDocument);
      if (!w || d === hooked) return;
      if (w.ketcher) { stop(); return; }
      if (w.location.href === "about:blank") return;
      hooked = d;
      if (d.readyState === "complete" && !d.querySelector("script[src]")) { fail(); return; }
      if (w.performance.getEntriesByType("resource").some((/** @type {any} */ r) => r.initiatorType === "script" && r.responseStatus >= 400)) { fail(); return; }
      w.addEventListener("error", on, true);
      fr.dataset.watching = "1";                         // for the tests: the page listens to this document
      off = () => { try { w.removeEventListener("error", on, true); } catch (_) { /* the window is gone */ } };
    } catch (_) { fail(); stop(); }                      // a frame that cannot be read is not the editor either
  };
  look();
  timer = setInterval(look, 50);
  return stop;
}
