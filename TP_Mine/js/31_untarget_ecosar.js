// @ts-check
// TPMINE-PRIVATE  ECOSAR by file exchange from the untargeted feature table (docs/agenti/ecosar.md): «ECOSAR input» downloads the `ID,SMILES` list of the features with a candidate
// structure, «ECOSAR results…» reads the file exported from ECOSAR and shows its predictions as the `_pred` columns joined to the table, with the rows left out and the IDs no row has.
// Every byte comes from the engine (`ecosar` of the molkit .wasm on the site, `feat/grafo` kind `ecosar` in the app, `mzlab-cli mol ecosar`); this file only builds the table text and draws.
(() => {
  "use strict";
  const G = /** @type {any} */ (window);
  // the words of the window (mzFinder is English only, outside the lang/ catalog); the engine's error keys get a short text here and keep the key
  const WHY = /** @type {Record<string, string>} */ ({ no_smiles: "no SMILES", bad_smiles: "SMILES with a comma, quote or line break", duplicate_id: "ID already used", no_id: "no ID", no_value: "no number (NES or text)" });
  const COLS = ["Feature", "Acute (mg/L, predicted)", "Chronic ChV (mg/L, predicted)", "Basis"];
  const TIP = { input: "Download the ID,SMILES list of the features with a candidate structure.", read: "Read the file exported from ECOSAR and join its predictions to the table.", save: "Download the table with the ECOSAR prediction columns." };
  const esc = (/** @type {any} */ s) => String(s ?? "").replace(/[&<>"]/g, c => /** @type {any} */ ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
  // one CSV field; line breaks become spaces so that line N of the text is row N-1 of the features
  const q = (/** @type {any} */ v) => { const s = v == null ? "" : String(v).replace(/[\r\n]+/g, " "); return /[,"]/.test(s) ? '"' + s.replace(/"/g, '""') + '"' : s; };
  const csv = (/** @type {any[][]} */ rows) => rows.map(r => r.map(q).join(",")).join("\n") + "\n";

  /** `ecosar-input/1` or `ecosar/1` text of a request: the native engine in the app, the molkit .wasm on the site */
  async function ask(/** @type {any} */ req) {
    const request = JSON.stringify(req);
    if (G.MZLAB_DESKTOP) {
      const base = /Windows/.test(navigator.userAgent) ? "http://mzlab.localhost/" : "mzlab://localhost/";
      const r = await fetch(base + "rpc", { method: "POST", body: JSON.stringify({ op: "feat/grafo", kind: "ecosar", request }) });
      const x = await r.text();
      if (r.status !== 200) throw x;
      return JSON.parse(x);
    }
    const m = await import(new URL("disegno-verifica.js", G.QTOOLS.ctx.base).href);
    return JSON.parse((await m.loadWasm()).ecosar(request));
  }
  const ERR = /** @type {Record<string, string>} */ ({ "error.ecosar.columns": "The file lacks a needed column (a result file needs ID, Organism, End Point and Concentration (mg/L))",
    "error.ecosar.empty": "The file is empty", "error.ecosar.none": "No feature has a SMILES that can go to ECOSAR", "error.ecosar.exists": "The table already has ECOSAR columns", "error.ecosar.table_id": "The table has no matching ID column" });
  /** the text of an engine error (`{error_key, params}`) with its key, or of anything else */
  function message(/** @type {any} */ e) {
    try { const j = JSON.parse(String(e)); if (j.error_key) return `${ERR[j.error_key] || "Engine error"} (${j.error_key})`; } catch (_) { /* not JSON */ }
    return e && e.message ? e.message : String(e);
  }

  const buttons = () => ` <button type="button" id="unt-x-ecosar" title="${TIP.input}">ECOSAR input</button><button type="button" id="unt-x-ecosar-read" title="${TIP.read}">ECOSAR results...</button><input type="file" id="unt-x-ecosar-file" hidden accept=".csv,.tsv,.txt" aria-label="ECOSAR result file">`;

  /** binds the buttons; `pick()` gives {s: the state of the window, feats: the features in scope} (28_untarget_export.js) */
  function bind(/** @type {HTMLElement} */ dlg, /** @type {() => any} */ pick) {
    const X = G.UNTX, $ = (/** @type {string} */ s) => /** @type {any} */ (dlg.querySelector(s));
    let out = $("#unt-ecosar");
    if (!out) { out = document.createElement("div"); out.id = "unt-ecosar"; out.className = "mut"; out.setAttribute("role", "status"); $("#unt-exp").closest(".row").after(out); }
    const why = (/** @type {string} */ r) => WHY[r] || r;
    const left = (/** @type {{what: string, why: string}[]} */ xs) => xs.length ? `<p>Left out (${xs.length}):</p><ul>${xs.map(x => `<li>${esc(x.what)}: ${esc(x.why)}</li>`).join("")}</ul>` : "";
    const busy = (/** @type {boolean} */ on) => { $("#unt-x-ecosar").disabled = on; $("#unt-x-ecosar-read").disabled = on; if (on) out.textContent = "Working..."; };

    $("#unt-x-ecosar").onclick = async () => {
      const { s, feats } = pick();
      busy(true);
      try {
        // the features in scope with the SMILES of their best candidate; the key (polarity and id) is the ID, unique over both polarities
        const r = await ask({ structures: csv([["id", "smiles"], ...feats.map((/** @type {any} */ f) => [f.key, (s.res.get(f.key) || {}).smiles || ""])]) });
        G.dl("ecosar_" + X.base(s.table) + ".csv", r.input, "text/csv;charset=utf-8", false);
        out.innerHTML = `<p>ECOSAR input: ${r.kept} of ${r.rows} features written.</p>`
          + left(r.skipped.map((/** @type {any} */ x) => ({ what: feats[x.line - 2] ? feats[x.line - 2].key : String(x.line), why: why(x.reason) })));
      } catch (e) { out.textContent = message(e); }
      busy(false);
    };
    $("#unt-x-ecosar-read").onclick = () => $("#unt-x-ecosar-file").click();
    $("#unt-x-ecosar-file").onchange = async () => {
      const file = $("#unt-x-ecosar-file").files[0]; $("#unt-x-ecosar-file").value = "";
      if (!file) return;
      const { s, feats } = pick();
      busy(true);
      try {
        const r = await ask({ read: await file.text(), table: csv([X.head(s.table), ...X.rows(s.table, s.res, feats)]), id: "key" });
        const inTable = r.structures.filter((/** @type {any} */ x) => !r.unmatched.includes(x.id)), num = (/** @type {any} */ v) => (v == null ? "" : String(v));
        out.innerHTML = `<table class="tp-ecosar"><caption>ECOSAR predictions for ${inTable.length} of ${r.structures.length} structures of the file: QSAR predictions, not measurements</caption><thead><tr>`
          + COLS.map(k => `<th scope="col">${esc(k)}</th>`).join("") + "</tr></thead><tbody>"
          + inTable.map((/** @type {any} */ x) => `<tr><th scope="row">${esc(x.id)}</th><td>${esc(num(x.acute_mg_l))}</td><td>${esc(num(x.chronic_mg_l))}</td><td>${esc([x.acute_basis, x.chronic_basis].filter(Boolean).join(" · "))}</td></tr>`).join("")
          + "</tbody></table>"
          + (r.unmatched.length ? `<p>In the file, no row of the table (${r.unmatched.length}): ${esc(r.unmatched.join(", "))}</p>` : "")
          + left(r.skipped.map((/** @type {any} */ x) => ({ what: "line " + x.line + " of the file", why: why(x.reason) })))
          + `<button type="button" id="unt-x-ecosar-save" title="${TIP.save}">Download table with predictions</button>`;
        $("#unt-x-ecosar-save").onclick = () => G.dl(X.base(s.table) + "_ecosar.csv", r.table, "text/csv;charset=utf-8", false);
      } catch (e) { out.textContent = message(e); }
      busy(false);
    };
  }

  G.UNTE = { buttons, bind };
})();
