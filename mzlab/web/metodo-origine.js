// @ts-strict
// Where and when a file was acquired, from `method/1.origin` (`acquired`, `source_path`; docs/agenti/method.md): two rows for the head of the Method window and one for the
// file info tab. The path is cut in the middle on one line, the tooltip has all of it and a button copies it; a value the file lacks gives no row. Lazy module
// (loadScript("m:metodo-origine.js")); every text from a file goes through EH().

const T = (/** @type {string} */ k) => I18N.t(k);
const cut = (/** @type {string} */ p) => (p.length > 44 ? `${p.slice(0, 18)}…${p.slice(-24)}` : p);
const pathCell = (/** @type {string} */ p) => `<span class="mo-path" style="display:inline-block;max-width:100%;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;vertical-align:bottom" tabindex="0" title="${EH(p)}">${EH(cut(p))}</span> <button type="button" class="bt" style="min-width:24px;min-height:24px" data-mcopy="${EH(p)}" aria-label="${EH(T("method.doc.path.copy"))}" title="${EH(T("method.doc.path.copy"))}">${EH(T("method.doc.copy"))}</button>`;
const whenText = (/** @type {any} */ a) => (typeof a === "string" && a ? a.replace("T", " ") : "");

/** [label, html] rows of an origin; `only` = "path" leaves the date out (the info tab has its own). @param {any} o @param {string} [only] @returns {[string, string][]} */
function items(o, only) {
  o = o || {};
  /** @type {[string, string][]} */ const r = [];
  if (only !== "path" && whenText(o.acquired)) r.push([T("method.doc.acquired"), EH(whenText(o.acquired))]);
  if (typeof o.source_path === "string" && o.source_path) r.push([T("method.doc.path"), pathCell(o.source_path)]);
  return r;
}
const rows = (/** @type {any} */ o) => items(o).map(([a, v]) => `<tr><th scope="row" class="muted" style="font-weight:normal;text-align:left">${EH(a)}</th><td>${v}</td></tr>`).join("");

// one listener for every copy button; the click is the gesture Safari wants
document.addEventListener("click", async e => {
  const b = e.target instanceof Element ? e.target.closest("[data-mcopy]") : null;
  if (!b) return;
  let ok = true; try { await clipboardCopy({ "text/plain": b.getAttribute("data-mcopy") || "" }); } catch (_) { ok = false; }
  const old = b.textContent; b.textContent = T(ok ? "int.copy.done" : "bn.noClip");
  setTimeout(() => { b.textContent = old; }, 1200);
});

/** @type {any} */ (window).METODO_ORIGIN = { items, rows };
