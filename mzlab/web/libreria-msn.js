// @ts-check
// «MSn tree» block of the library window and of the «Libraries» tab (ident-pannello.js): for a file with MS3 or deeper scans the precursor tree is searched in the
// local msn-lib/1 library through the same engine route as the fragmentation graph (api/msnlib/search). Candidates only.
import { searchRow } from "./infusione-grafo-cerca.js";

/** Adds the block under the mirror when the file has a precursor tree; filled at the first opening, never on idle.
 * @param {HTMLElement} dialog @param {any} file */
export function mountMsn(dialog, file) {
  const INF = /** @type {any} */ (window).INF;
  if (!file || !INF?.isInf?.(file) || dialog.querySelector("#lw-msn")) return;
  const box = document.createElement("details");
  box.id = "lw-msn";
  box.className = "lw-more";
  const head = document.createElement("summary");
  head.className = "sm";
  head.textContent = I18N.t("lw.msn.title");
  head.title = I18N.t("lw.msn.tip");
  const host = document.createElement("div");
  host.className = "sm";
  box.append(head, host);
  box.addEventListener("toggle", () => { if (box.open && !host.firstChild) searchRow(host, file); });
  dialog.append(box);
}
