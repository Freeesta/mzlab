// @ts-strict
// «Send report» of the error box (errori.js loads this module on click). A dialog shows the exact text of the report (version, system, recent errors: bug-report-testo.js
// kind «crash», no file names, no data), an optional note of the user, and two actions: open a new public GitHub issue with that text (the user presses «Submit» there) or copy it.
// Nothing is sent by the site and nothing is sent without this dialog being read and a link pressed.
import { campiDiagnostica, righe, rapporto, titolo, urlIssue, TIPI } from "./bug-report-testo.js";
import { istantanea, nomi } from "./bug-report-dati.js";

/** @type {any} */
const W = window;
const t = (/** @type {string} */ k) => (W.I18N ? W.I18N.t(k) : k);
const ID = "errrep";
const CSS = `#${ID}{max-width:min(640px,calc(100vw - 24px));width:100%;background:var(--panel);color:var(--ink);border:1px solid var(--line);border-radius:8px;padding:16px}
#${ID} h2{margin:0 0 8px;font-size:1.125rem}#${ID} p,#${ID} label{font-size:.8125rem}#${ID} textarea{display:block;width:100%;box-sizing:border-box;font:12px/1.4 ui-monospace,Menlo,Consolas,monospace;color:var(--ink);background:var(--bg);border:1px solid var(--line);border-radius:6px;padding:6px 8px;margin:4px 0 10px}
#${ID} .er-act{display:flex;flex-wrap:wrap;gap:8px;align-items:center}#${ID} .er-act>*{min-height:32px;display:inline-flex;align-items:center;padding:0 12px;border-radius:6px;border:1px solid var(--line);background:var(--panel);color:var(--ink);font:inherit;font-weight:600;cursor:pointer;text-decoration:none}
#${ID} .er-act .er-go{background:var(--accent);border-color:var(--accent);color:var(--bg)}#${ID} :is(button,a,textarea):focus-visible{outline:2px solid var(--accent);outline-offset:2px}`;

/** The report of the errors seen now: the snapshot goes through the same anonymising fields of the bug report. @param {string} what the user's note */
export async function testo(what = "") {
  const fields = campiDiagnostica(await istantanea(), nomi(), W.DIAG ? (/** @type {string} */ s) => W.DIAG.pulisci(s, 400) : undefined, TIPI.crash.keys);
  const body = rapporto({ what: what.trim() || t("errrep.none"), kind: "crash", diag: righe(fields) }, t);
  const u = urlIssue({ kind: "crash", title: titolo(what, t("errrep.empty"), TIPI.crash.prefix), body, ambiente: navigator.userAgent, cut: "\n\n" + t("errrep.cut") });
  return { body, url: u.url, truncated: u.truncated };
}

/** Opens (or refreshes) the dialog. */
export async function apri() {
  if (!document.getElementById(ID + "-st")) { const st = document.createElement("style"); st.id = ID + "-st"; st.textContent = CSS; document.head.appendChild(st); }
  let d = /** @type {HTMLDialogElement | null} */ (document.getElementById(ID));
  if (!d) {
    d = document.createElement("dialog"); d.id = ID; d.setAttribute("aria-labelledby", ID + "-h");
    /** @param {string} tag @param {string} [cls] @param {Record<string, string>} [at] */
    const el = (tag, cls = "", at = {}) => { const e = document.createElement(tag); if (cls) e.className = cls; for (const k of Object.keys(at)) e.setAttribute(k, at[k]); return e; };
    const act = el("div", "er-act"), go = el("a", "er-go", { target: "_blank", rel: "noopener noreferrer", href: "#" });
    act.append(go, el("button", "er-copy", { type: "button" }), el("button", "er-close", { type: "button" }));
    d.append(el("h2", "", { id: ID + "-h" }), el("p", "er-intro"), el("label", "er-nl", { for: ID + "-note" }), el("textarea", "", { id: ID + "-note", rows: "2" }),
      el("label", "er-tl", { for: ID + "-txt" }), el("textarea", "", { id: ID + "-txt", rows: "12", readonly: "" }), act, el("p", "er-st", { role: "status", "aria-live": "polite" }));
    document.body.appendChild(d);
    const q = (/** @type {string} */ s) => /** @type {any} */ (d).querySelector(s);
    const fill = async () => { const r = await testo(q("#" + ID + "-note").value); q("#" + ID + "-txt").value = r.body; q(".er-go").href = r.url; q(".er-st").textContent = r.truncated ? t("errrep.cutNote") : ""; };
    q("#" + ID + "-note").addEventListener("input", fill);
    q(".er-copy").onclick = async () => { try { await clipboardCopy({ "text/plain": q("#" + ID + "-txt").value }); q(".er-st").textContent = t("errrep.copied"); } catch (_) { q("#" + ID + "-txt").select(); } };
    q(".er-close").onclick = () => /** @type {HTMLDialogElement} */ (d).close();
    d.addEventListener("close", () => d && d.remove());
    q("h2").textContent = t("errrep.title"); q(".er-intro").textContent = t("errrep.intro"); q(".er-nl").textContent = t("errrep.note"); q(".er-tl").textContent = t("errrep.text");
    q(".er-go").textContent = t("errrep.open"); q(".er-go").title = t("errrep.open.tip"); q(".er-copy").textContent = t("errrep.copy"); q(".er-copy").title = t("errrep.copy.tip"); q(".er-close").textContent = t("errrep.close");
    await fill();
  }
  if (!d.open) d.showModal();
}
