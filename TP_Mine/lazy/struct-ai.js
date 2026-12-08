// @ts-check
// TPMINE-PRIVATE  TPSTRUCTAI: «Propose structures» in the Structure slot of a feature (the Slots tab, 48_tp_slots.js), only when the assistant is on. The click shows the text card of
// `structure-task/1` (Rust, molkit `structure_task` or the app's `feat/grafo`) exactly as it will be sent; «Send» makes ONE call of the role `structures` (llm/llm-one.js, request and log
// `llmlog/1` by Rust) and its answer is checked by Rust (`structure-proposals/1`: SMILES read, formula, ion deltas, `mol check`, never a level). Each proposal: drawing, facts, pros and
// cons, and Accept (the chemist's structure, `TPDEC.setStructure`, actor user; the level is never touched), Edit (opens Draw) and Discard. Texts in English; colours from CSS variables.
(() => {
  "use strict";
  const G = /** @type {any} */ (window);
  const esc = (/** @type {any} */ s) => String(s ?? "").replace(/[&<>"]/g, c => /** @type {any} */ ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
  const num = (/** @type {any} */ v, /** @type {number} */ d) => (typeof v === "number" && Number.isFinite(v) ? v.toFixed(d) : "–");
  /** the words of the errors this panel can meet (mzFinder has no language catalogue); any other key is shown as it is */
  const ERR = /** @type {Record<string, string>} */ ({
    "err.llm.consent": "The consent for this provider is gone or the assistant is switched off: nothing was sent.",
    "err.llm.key.missing": "The provider needs a key that this page does not hold: nothing was sent.",
    "err.llm.limit.spend": "The spending limit of the assistant is reached: nothing more is sent.",
    "err.llm.network": "The assistant could not be reached.",
    "err.llm.replay.exhausted": "The recording has no more turns.",
    "err.llm.replay.mismatch": "The recorded answer does not match this request.",
    "err.llm.structure.task": "The request is not a feature card or a structure task of the assistant.",
    "err.llm.structure.answer": "The assistant's answer holds no structure proposal.",
    "err.llm.structure.smiles": "The proposed SMILES could not be read.",
  });
  const words = (/** @type {any} */ e) => { const k = e && (e.key || e.message) || String(e); return ERR[k] || k; };
  // served from static/mzfinder/lazy/, the module from static/llm/ (a variable: the source tree has another layout)
  const ONE = "../../llm/llm-one.js";

  const CSS = `
.tp .tpai{margin:6px 0 0;display:flex;flex-direction:column;gap:6px}.tp .tpai-bar{display:flex;flex-wrap:wrap;gap:6px;align-items:center}
.tp .tpai button{min-height:24px;border-radius:6px}.tp .tpai pre{margin:0;padding:4px 6px;max-height:180px;overflow:auto;white-space:pre-wrap;font-size:11px;border:1px solid var(--line);border-radius:6px;background:var(--bg)}
.tp .tpai-p{margin:0;font-size:12px}.tp .tpai-p.m{color:var(--muted)}.tp .tpai-p.bad{color:var(--bad)}
.tp .tpai-prop{border:1px solid var(--line);border-radius:6px;padding:4px 6px;background:var(--panel)}.tp .tpai-prop h5{margin:0 0 2px;font-size:12px;display:flex;justify-content:space-between;gap:6px}
.tp .tpai-prop[data-state=discarded]{border-style:dashed}.tp .tpai-prop[data-state=accepted]{border-color:var(--ok)}.tp .tpai-prop ul{margin:2px 0;padding:0 0 0 16px;font-size:12px}
.tp .tpai-prop table{font-size:11px;border-collapse:collapse}.tp .tpai-prop td,.tp .tpai-prop th{padding:0 6px 0 0;text-align:left;font-weight:400}.tp .tpai-svg svg{max-width:100%;max-height:140px}
@media(pointer:coarse){.tp .tpai button{min-height:40px}}`;

  /** whether the assistant may be offered here: profile «research» (administrator mode or the app), switched on, a provider and its consent (llm-one.js checks again before sending) */
  function on() {
    const read = (/** @type {string} */ k) => { try { return JSON.parse(localStorage.getItem(k) || "{}") || {}; } catch (_) { return {}; } };
    let admin = false; try { admin = localStorage.getItem(typeof NOMI !== "undefined" ? NOMI.KEY("admin") : "mzlab.admin") === "1"; } catch (_) { /* blocked */ }
    const s = read("mzlab.llm");
    return (admin || !!G.MZLAB_DESKTOP) && s.on === true && !!s.provider && !!read("mzlab.llm.consensus")[s.provider];
  }

  /** the evidence of one checked proposal: formula, mass, the ions against the card, the check of `mol check` (every number is Rust's) @param {any} p */
  function facts(p) {
    const ck = p.check || {}, ok = ck.ok ? "✓ the structure reads" : `✗ ${esc(ck.error ? words({ key: ck.error }) : "the check found problems")}`;
    const ions = (p.ions || []).map((/** @type {any} */ i) => `<tr><th scope="row">${esc(i.ion)}</th><td>${num(i.mz, 4)}</td><td>${num(i.delta_da, 4)}</td><td>${num(i.delta_ppm, 1)}</td></tr>`).join("");
    return `<p class="tpai-p"><code>${esc(p.smiles)}</code></p><p class="tpai-p">${p.formula ? `${esc(p.formula)} · monoisotopic ${num(p.mono_mass, 4)}` : "No formula: the SMILES could not be read"} · ${ok}${(ck.warnings || []).length ? ` · warnings ${esc(ck.warnings.join(", "))}` : ""}</p>`
      + (ions ? `<table aria-label="Ions of proposal ${p.n} against the feature m/z"><thead><tr><th>Ion</th><th>m/z</th><th>Δ Da</th><th>Δ ppm</th></tr></thead><tbody>${ions}</tbody></table>` : "")
      + `<p class="tpai-p m">Pros</p><ul>${(p.pros || []).map((/** @type {string} */ x) => `<li>${esc(x)}</li>`).join("") || "<li>none given</li>"}</ul>`
      + `<p class="tpai-p m">Cons</p><ul>${(p.cons || []).map((/** @type {string} */ x) => `<li>${esc(x)}</li>`).join("") || "<li>none given</li>"}</ul>`;
  }

  /** the log of a choice in the operation log of the notebook (actor user), when the page has one @param {string} op @param {any} details */
  const logOp = (op, details) => { if (G.WORKFLOW && G.WORKFLOW.logOp) G.WORKFLOW.logOp(op, details, "user"); };

  /**
   * One proposal with Accept / Edit / Discard.
   * @param {HTMLElement} list @param {any} p @param {{ id: number, series: any, rk: string } } c @param {(t: string) => void} say
   */
  function proposal(list, p, c, say) {
    const box = document.createElement("article"); box.className = "tpai-prop"; box.dataset.ai = "proposal"; box.dataset.n = String(p.n); box.dataset.state = "proposed";
    box.setAttribute("aria-label", `Proposal ${p.n}: ${p.name || p.smiles}`);
    const st = document.createElement("span"); st.className = "tpai-p m"; st.textContent = "proposed by the assistant";
    const h = document.createElement("h5"); h.innerHTML = `<span>${p.n}. ${esc(p.name || "unnamed")}</span>`; h.appendChild(st);
    const pic = document.createElement("div"); pic.className = "tpai-svg";
    box.append(h, pic); box.insertAdjacentHTML("beforeend", facts(p));
    if (p.formula && G.TPMOL) G.TPMOL.svg(p.smiles, { mode: "plain", delta: "", label: `Proposal ${p.n}: ${p.name || p.smiles}` }).then((/** @type {string | null} */ svg) => { if (svg) pic.innerHTML = svg; }).catch(() => undefined);   // a whole structure: brackets would say «a change somewhere here»
    const bar = document.createElement("div"); bar.className = "tpai-bar";
    const btn = (/** @type {string} */ k, /** @type {string} */ t, /** @type {string} */ tip) => { const b = document.createElement("button"); b.type = "button"; b.dataset.ai = k; b.textContent = t; b.title = tip; bar.appendChild(b); return b; };
    const acc = btn("accept", "Accept", "Keep this structure as your choice for the row; the level stays yours");
    const edit = btn("edit", "Edit", "Open this structure in Draw to change it");
    const dis = btn("discard", "Discard", "Set this proposal aside");
    const can = !!(G.TPDEC && c.series && c.rk && p.formula);
    acc.disabled = !can;
    let replace = false;
    acc.onclick = () => {
      const ok = G.TPDEC.setStructure(c.series, c.rk, { smiles: p.smiles, name: p.name || "", from: "assistant" }, replace);
      if (!ok) { replace = true; acc.textContent = "Replace mine"; say("A structure is already chosen for this row: press «Replace mine» to put this one in its place."); return; }
      for (const o of /** @type {NodeListOf<HTMLElement>} */ (list.querySelectorAll('[data-ai="proposal"][data-state="accepted"]'))) { o.dataset.state = "proposed"; const s = o.querySelector("h5 .tpai-p"); if (s) s.textContent = "proposed by the assistant"; }
      box.dataset.state = "accepted"; st.textContent = "✓ accepted by you"; acc.textContent = "Accept"; replace = false;
      logOp("structure_accept", { id: c.id, smiles: p.smiles, name: p.name || "", from: "assistant" });
      say(`Proposal ${p.n} is now your structure for this row. The level is unchanged.`);
    };
    edit.disabled = !p.formula;
    edit.onclick = async () => {
      try { if (typeof G.setView === "function") G.setView("draw"); await G.TPDraw.load(p.smiles); logOp("structure_edit", { id: c.id, smiles: p.smiles, from: "assistant" }); }
      catch (e) { say(`Draw could not open the structure: ${words(e)}`); }
    };
    dis.onclick = () => {
      box.dataset.state = "discarded"; st.textContent = "– discarded"; acc.disabled = edit.disabled = dis.disabled = true;
      logOp("structure_discard", { id: c.id, smiles: p.smiles, from: "assistant" });
    };
    box.appendChild(bar); list.appendChild(box);
  }

  /**
   * Mounts the button and its panel in `body` (the Structure slot).
   * @param {HTMLElement} body
   * @param {{ id: number, parent: string | null, docs: () => Promise<string>, structure: (kind: string, req: string) => Promise<string>, series: any, rk: string }} c
   */
  function mount(body, c) {
    if (!on()) return false;
    if (!document.getElementById("tpai-css")) { const s = document.createElement("style"); s.id = "tpai-css"; s.textContent = CSS; document.head.appendChild(s); }
    const wrap = document.createElement("div"); wrap.className = "tpai";
    const open = document.createElement("button"); open.type = "button"; open.dataset.ai = "open"; open.textContent = "Propose structures";
    open.title = "Show what the assistant would get for this feature, before anything is sent"; open.setAttribute("aria-expanded", "false");
    const panel = document.createElement("div"); panel.className = "tpai"; panel.hidden = true; panel.dataset.ai = "panel";
    const say = document.createElement("p"); say.className = "tpai-p"; say.setAttribute("role", "status");
    wrap.append(open, panel); body.appendChild(wrap);
    /** @type {any} */ let task = null, run = null;
    /** @type {(t: string, cls?: string) => void} */ const tell = (t, cls = "") => { say.textContent = t; say.className = `tpai-p ${cls}`; };

    open.onclick = async () => {
      if (!panel.hidden) { panel.hidden = true; open.setAttribute("aria-expanded", "false"); return; }
      panel.hidden = false; open.setAttribute("aria-expanded", "true"); panel.innerHTML = ""; panel.appendChild(say); tell("Reading the card…", "m");
      try {
        const docs = JSON.parse(await c.docs());
        task = JSON.parse(await c.structure("structure_task", JSON.stringify(c.parent ? { docs, parent: c.parent } : { docs })));
      } catch (e) { tell(words(e), "bad"); return; }
      // the card the user reads is the one that is sent: nothing else of the table leaves the page
      panel.insertAdjacentHTML("afterbegin", `<p class="tpai-p">This text card is what the assistant will get, with its fixed instructions (up to ${esc(task.max_proposals)} structures, no level):</p>`
        + `<pre data-ai="card" tabindex="0" aria-label="Text card sent to the assistant">${esc(task.card)}</pre>`);
      const bar = document.createElement("div"); bar.className = "tpai-bar";
      const send = document.createElement("button"); send.type = "button"; send.dataset.ai = "send"; send.textContent = "Send"; send.title = "Send this card to the assistant once";
      const logB = document.createElement("button"); logB.type = "button"; logB.dataset.ai = "log"; logB.textContent = "Log"; logB.title = "Download the log of the calls of this panel"; logB.disabled = true;
      bar.append(send, logB); say.before(bar);
      const list = document.createElement("div"); list.className = "tpai"; list.dataset.ai = "list"; panel.appendChild(list);
      tell("Nothing has been sent yet.", "m");
      logB.onclick = async () => { try { if (run && G.dl) G.dl(`structures_${c.id}.llmlog.jsonl`, await run.log(), "application/x-ndjson"); } catch (e) { tell(words(e), "bad"); } };
      send.onclick = async () => {
        send.disabled = true; tell("Asking the assistant…", "m");
        try {
          if (!run) { const mod = /** @type {any} */ (await import(ONE)); run = new mod.OneRun("structures"); }
          const answer = await run.call({ "structure-task/1": task });
          const out = JSON.parse(await c.structure("structure_proposals", JSON.stringify({ task, answer })));
          list.innerHTML = "";
          for (const p of out.proposals) proposal(list, p, c, t => tell(t));
          const notes = (out.choices || []).map((/** @type {string} */ x) => `<li>${esc(x)}</li>`).join("");
          if (notes) list.insertAdjacentHTML("beforeend", `<details data-ai="choices"><summary>What the check removed</summary><ul>${notes}</ul></details>`);
          tell(`${out.proposals.length} proposal${out.proposals.length === 1 ? "" : "s"}. Accept, edit or discard each; the level stays yours.`);
        } catch (e) { tell(words(e), "bad"); }
        finally { send.disabled = false; logB.disabled = !run; }
      };
    };
    return true;
  }

  G.TPSTRUCTAI = { mount, on };
})();
