// @ts-strict
// @ts-check
"use strict";
// Search box (the 🔍 button of the toolbar, Ctrl+K / ⌘K): one field for commands, numbers and formulas.
// Words are looked up among the commands of BARRA.commands (by name, without accents, by partial words); a number or a
// formula also gets "compatible with" rows from ricerca.js (shown above the commands). Empty: first what is not in the bar at this width, then the recent commands.
// Enter runs, ↑ ↓ move, Esc closes (keys only, no printed hint). The list of commands is the one of barra.js: nothing is registered here.

// Pure helpers of the box, outside the module closure (the closure keeps only the state and the DOM).
const PAL_GROUPS = ["tools", "hr", "panel", "graphs", "app"], PAL_RECENT = "mzlab.pal.recent", PAL_RECENT_N = 5;
const palNorm = (/** @type {unknown} */ s) => String(s == null ? "" : s).normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();
const palGroupOf = (/** @type {any} */ c) => (c.group || (c.item || c.hr ? "hr" : "tools"));
const palKw = (/** @type {any} */ c) => I18N.t(`cmd.${c.id}.kw`);

// every word of the query must be inside the name, the short label or the keywords; names count more than keywords
function palSearch(/** @type {string} */ q, /** @type {any[]} */ cands) {
  const toks = palNorm(q).split(/\s+/).filter(Boolean);
  const out = [];
  cands.forEach((c, i) => {
    const name = palNorm(BARRA.name(c)), lab = palNorm(BARRA.lab(c)), k = palNorm(palKw(c));
    let score = 0;
    for (const w of toks) {
      const inName = name.indexOf(w);
      if (inName >= 0) score += (inName === 0 || name[inName - 1] === " ") ? 0 : 1;
      else if (lab.includes(w)) score += 2;
      else if (k.includes(w)) score += 3;
      else return;
    }
    out.push({ c, score, i });
  });
  out.sort((a, b) => a.score - b.score || PAL_GROUPS.indexOf(palGroupOf(a.c)) - PAL_GROUPS.indexOf(palGroupOf(b.c)) || a.i - b.i);
  return out.map(x => x.c);
}

// recent commands (ids in localStorage, optional: the page works without it)
const palRecentIds = () => { try { const a = JSON.parse(localStorage.getItem(PAL_RECENT) || "[]"); return Array.isArray(a) ? a.filter(x => typeof x === "string") : []; } catch (_) { return []; } };
const palRemember = (/** @type {string} */ id) => { try { localStorage.setItem(PAL_RECENT, JSON.stringify([id, ...palRecentIds().filter(x => x !== id)].slice(0, PAL_RECENT_N))); } catch (_) { /* no storage */ } };

// the key of a command that is also an action of the registry (field `azione`): the text of its shortcut, as the system writes it
const palKey = (/** @type {any} */ c) => { const a = c.azione && typeof AZIONI !== "undefined" ? AZIONI.get(c.azione) : null; return a && a.shortcut ? `<kbd class="pal-k">${EH(AZIONI.keyText(a.shortcut))}</kbd>` : ""; };

// a selectable row: icon, text (html), tail (html), accessible name, action
// a command the open files cannot run stays in the list, grey, its reason in place of the group (BARRA.why)
const palCmdRow = (/** @type {any} */ c) => { const dis = BARRA.why(c); return { ic: c.ic(), html: EH(BARRA.name(c)), dis, tail: palKey(c) + `<span class="pal-g">${EH(dis || I18N.t(`pal.grp.${palGroupOf(c)}`))}</span>`, run: () => { if (!c.teo) palRemember(c.id); c.run(); } }; };
const palResRow = (/** @type {any} */ r) => ({ ic: r.ic, html: r.html, tail: (r.chip ? `<span class="pal-c">${EH(r.chip)}</span>` : "") + (r.detail ? `<span class="pal-g">${EH(r.detail)}</span>` : ""), run: r.run, expand: r.expand ? r.expand.map(palResRow) : null });

// the blocks with a row that has «expand» (the other ions) replaced by its rows
const palExpanded = (/** @type {{title: string, rows: any[]}[]} */ blocks, /** @type {any} */ r) => blocks.map(b => ({ ...b, rows: b.rows.flatMap(x => x === r ? r.expand : [x]) }));

// blocks [{title, rows}] -> the html of the list (group titles only with several blocks or an empty query) and its selectable rows
function palList(/** @type {{title: string, rows: any[]}[]} */ blocks, /** @type {string} */ query, /** @type {boolean} */ pending) {
  const full = blocks.filter(b => b.rows.length), rows = [];
  let html = "";
  for (const b of full) {
    if (full.length > 1 || !query) html += `<li class="pal-h" role="presentation">${EH(b.title)}</li>`;
    for (const r of b.rows) {
      const i = rows.push(r) - 1;
      html += `<li role="option" id="pal-o-${i}" data-i="${i}" aria-selected="false"${r.dis ? ` aria-disabled="true" title="${EH(r.dis)}"` : ""}><span class="pal-i" aria-hidden="true">${r.ic}</span><span class="pal-t">${r.html}</span>${r.tail}</li>`;
    }
  }
  // the «nothing found» line lives outside the listbox, which must hold options only
  const note = query && !rows.length && !pending ? I18N.t("pal.empty") : "";
  return { html, rows, note };
}

const PALETTE = (() => {
  let box = null, input = null, list = null, live = null, note = null;
  let rows = [], shown = [];      // shown: the blocks on screen
  let sel = 0;
  let prev = null;
  let seq = 0, timer = 0;
  const MAX_CMD = 12;

  const t = (k, p) => I18N.t(k, p);

  function candidates() {
    return BARRA.commands.filter(c => c.run && !c.items && !c.link && c.id !== "search" && BARRA.visible(c, true));      // found with any data: what the files cannot do is a grey row with the reason
  }
  const search = q => palSearch(q, candidates());

  function build() {
    box = document.createElement("div");
    box.id = "paletta";
    box.hidden = true;
    box.setAttribute("role", "dialog");
    box.setAttribute("aria-modal", "true");
    box.setAttribute("aria-label", t("pal.title"));
    box.innerHTML = `<div class="pal-b"><input type="text" id="pal-in" role="combobox" aria-expanded="false" aria-controls="pal-l" aria-autocomplete="list" aria-label="${EH(t("pal.title"))}" placeholder="${EH(t("pal.placeholder"))}" autocomplete="off" autocapitalize="off" spellcheck="false">` +
      `<ul id="pal-l" role="listbox" aria-label="${EH(t("pal.title"))}"></ul><div id="pal-e" class="pal-e"></div><span id="pal-n" role="status" aria-live="polite" class="pal-sr"></span></div>`;
    document.body.appendChild(box);
    input = box.querySelector("#pal-in");
    list = box.querySelector("#pal-l");
    live = box.querySelector("#pal-n");
    note = box.querySelector("#pal-e");
    input.addEventListener("input", () => render(input.value));
    input.addEventListener("keydown", onKey);
    box.addEventListener("pointerdown", e => { if (e.target === box) close(true); });
    list.addEventListener("click", e => { const li = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("li[data-i]")); if (li) run(+(li.dataset.i || 0)); });
    list.addEventListener("pointermove", e => { const li = /** @type {HTMLElement | null} */ (/** @type {HTMLElement} */ (e.target).closest("li[data-i]")); if (li && +(li.dataset.i || 0) !== sel) mark(+(li.dataset.i || 0), false); });
  }

  function paint(blocks, pending) {
    shown = blocks;
    const r = palList(blocks, input.value.trim(), pending);
    rows = r.rows;
    const egg = window.EGGS ? EGGS.lineHtml(input.value) : "";      // EGGS: a joke line above the rows, never an option
    list.innerHTML = egg + r.html;
    list.hidden = !rows.length && !egg;
    input.setAttribute("aria-expanded", String(rows.length > 0));
    note.textContent = window.EGGS ? EGGS.empty(r.note) : r.note;
    sel = Math.min(sel, Math.max(rows.length - 1, 0));
    if (rows.length) mark(sel, false); else input.setAttribute("aria-activedescendant", "");
    live.textContent = rows.length ? (input.value.trim() ? t("pal.count", { n: rows.length }) : "") : pending || !input.value.trim() ? "" : t("pal.empty");
  }

  function render(q) {
    const my = ++seq, s = q.trim();
    clearTimeout(timer);
    sel = 0;
    const outIds = new Set(s ? [] : BARRA.notInBar().map(c => c.id));
    const cmds = s ? search(q).slice(0, MAX_CMD).map(palCmdRow) : palRecentIds().filter(id => !outIds.has(id)).map(id => candidates().find(c => c.id === id)).filter(Boolean).map(palCmdRow);
    const out = s ? [] : BARRA.notInBar().map(palCmdRow);      // the tools and links that are not in the bar at this width come first
    const cmdBlock = { title: t(s ? "pal.grp.commands" : "pal.grp.recent"), rows: cmds };
    const rich = s && window.RICERCA;      // the engine reads the text (search/1): a number, a formula, a jump, or a name of the lists (rows below the commands)
    paint([...(out.length ? [{ title: t("pal.grp.notinbar"), rows: out }] : []), cmdBlock], !!rich);
    if (!rich) return;
    // numbers and formulas ask the engine: a short wait so that a fast typist does not send every key
    timer = window.setTimeout(async () => {
      const r = await RICERCA.risultati(s);
      if (my !== seq) return;
      const blk = g => ({ title: g.title, rows: g.rows.map(palResRow) });
      paint(r.kind === "word" ? [cmdBlock, ...r.groups.map(blk)] : [...r.groups.map(blk), cmdBlock], false);
    }, 150);
  }

  function mark(i, scroll = true) {
    if (!rows.length) return;
    sel = (i + rows.length) % rows.length;
    list.querySelectorAll("li[data-i]").forEach(li => li.setAttribute("aria-selected", String(+(li.dataset.i || 0) === sel)));
    input.setAttribute("aria-activedescendant", "pal-o-" + sel);
    const li = list.querySelector(`#pal-o-${sel}`);
    if (li && scroll) li.scrollIntoView({ block: "nearest" });
  }

  function onKey(e) {
    if (e.key === "ArrowDown") { e.preventDefault(); mark(sel + 1); }
    else if (e.key === "ArrowUp") { e.preventDefault(); mark(sel - 1); }
    else if (e.key === "Enter") { e.preventDefault(); run(sel); }
    else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); close(true); }
    else if (e.key === "Tab") { e.preventDefault(); mark(sel + (e.shiftKey ? -1 : 1)); }
  }

  function run(i) {
    const r = rows[i];
    if (!r) return;
    if (r.dis) return;      // what the open files cannot do: the reason is on the row, nothing runs
    if (r.expand) { paint(palExpanded(shown, r), false); mark(i, false); return; }      // «other ions»: shown in place, the box stays open
    close(false);
    setTimeout(() => { if (prev && document.contains(prev)) { try { prev.focus({ preventScroll: true }); } catch (_) { /* gone */ } } r.run(); }, 0);
  }

  function open() {
    loadScript("ricerca.js").catch(e => console.error(e));
    loadScript("m:eggs.js").then(() => { if (box && !box.hidden && input.value) render(input.value); }).catch(e => console.error(e));      // EGGS      // the results part: not in the start-up list, there before the first key is typed
    if (!box) build();
    if (!box.hidden) { input.focus(); return; }
    prev = document.activeElement;
    box.hidden = false; const pb = /** @type {HTMLElement | null} */ (box.querySelector(".pal-b")); if (pb) window.CLOSABLE?.add(pb, () => close(true));
    input.value = "";
    render("");
    input.focus();
  }

  function close(restore) {
    if (!box || box.hidden) return;
    box.hidden = true;
    if (restore && prev && document.contains(prev)) { try { prev.focus({ preventScroll: true }); } catch (_) { /* gone */ } }
  }

  document.addEventListener("keydown", e => {
    if ((e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && (e.key === "k" || e.key === "K")) {
      if (document.documentElement.classList.contains("phone")) return;
      e.preventDefault();
      if (box && !box.hidden) close(true); else open();
    }
  }, true);

  return { open, close, search, get isOpen() { return !!box && !box.hidden; } };
})();

if (typeof window !== "undefined") window.PALETTE = PALETTE;
