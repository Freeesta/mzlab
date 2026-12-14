// Display only. The shared peak table owns filtering, ranking and formatting.
// Link by source object and original index, including peaks with identical printed m/z.
const t = (id, params) => I18N.t("slist." + id, params);
function add(parent, type, text = "") {
  const node = document.createElement(type);
  node.textContent = text;
  parent.append(node);
  return node;
}
function button(parent, text, action) {
  const b = add(parent, "button", text);
  b.type = "button";
  b.onclick = action;
  return b;
}

// Only numeric cells change decimal separator. Text annotations stay in a single
// cell and must not become spreadsheet formulas when the TSV is pasted.
function sheetCell(text, comma, annotation = false) {
  if (!annotation) return comma ? text.replace(".", ",") : text;
  const clean = text.replace(/[\t\r\n]/g, " ");
  return /^\s*[=+@-]/.test(clean) ? "'" + clean : clean;
}
function currentTSV(headers, body, comma) {
  const columns = Array.from(headers.cells).filter(h => !h.hidden);
  const head = columns.map(h => h.textContent);
  const lines = Array.from(body.rows, row => columns.map(h =>
    sheetCell(row.cells[h.cellIndex].textContent, comma, h.hasAttribute("data-candidate"))));
  return TABPICCHI.tsv({head, body:lines});
}

// A private drawing object drops the zoom-specific base peak. TABPICCHI keeps
// the panel's resolution and original y0 values. No source array is modified.
function fullTSV(p, comma) {
  const a = p._a, d = a.data[0].d;
  const full = {level:p.level, prec:p.prec, zoom:null,
    _a:{...a, _ptop:null}, _tp:{sort:"mz", thr:0, max:d.mz.length, lab:false}};
  const r = TABPICCHI.indexedRows(full);
  r.head[2] = t("rel");
  if (comma) for (const row of r.body) {
    for (let i=0; i<row.length; i++) row[i] = sheetCell(row[i], true);
  }
  return r.body.length ? TABPICCHI.tsv(r) : "";
}

function manualCopy(host, text) {
  const dialog = add(host, "dialog");
  dialog.className = "sl-manual";
  dialog.setAttribute("aria-label", t("manual"));
  const label = add(dialog, "label", t("manual"));
  const area = add(label, "textarea");
  area.readOnly = true;
  area.wrap = "off";
  area.value = text;
  button(dialog, I18N.t("tabp.close"), () => dialog.close());
  dialog.onclose = () => dialog.remove();
  dialog.showModal();
  area.focus();
  area.select();
}

export function spectrumList(p, {toolbar, layout, plot, options, candidate, onMode}) {
  const views = add(toolbar, "div");
  views.className = "sl-modes";
  views.setAttribute("role", "group");
  views.setAttribute("aria-label", t("mode"));
  const modes = ["plot", "list", "both"];
  const buttons = modes.map(id => button(views, t(id), () => setMode(id)));
  const list = add(layout, "section");
  list.className = "sl-list";
  const scroll = add(list, "div");
  scroll.className = "sl-scroll";
  scroll.tabIndex = 0;
  scroll.setAttribute("role", "region");
  scroll.setAttribute("aria-label", t("measured"));
  const table = add(scroll, "table");
  add(table, "caption", t("measured")).className = "sr-only";
  const headers = add(add(table, "thead"), "tr");
  const body = add(table, "tbody");
  const footer = add(list, "footer");
  const count = add(footer, "span");
  count.setAttribute("role", "status");
  const reference = add(footer, "span");
  const live = add(footer, "span");
  live.className = "sr-only";
  live.setAttribute("role", "status");
  const commands = add(footer, "div");
  commands.className = "sl-commands";
  const copyList = button(commands, t("copy"), () => copy());
  const copyAll = button(commands, t("copyAll"), () => copy(true));
  copyList.title = t("copyTip");
  copyAll.title = t("allTip");
  const feedback = add(commands, "span");
  feedback.setAttribute("role", "status");
  const cols = add(options, "div");
  cols.className = "sl-options";
  const hidden = new Set([3,4]);
  let mode, data, active, sort, ascending, schema, anchor, customSort = false;
  const rows = new Map();

  let comma = false, timer, request = 0;
  function report(message) {
    clearTimeout(timer);
    feedback.textContent = message;
    timer = setTimeout(() => { feedback.textContent = ""; }, 3000);
  }
  async function copy(all = false) {
    const id = ++request;
    if (!data || data !== p._a?.data?.[0]?.d || mode === "plot") return false;
    const text = all ? fullTSV(p, comma) : rows.size && currentTSV(headers, body, comma);
    if (!text) { report(t("none")); return false; }
    try {
      await clipboardCopy({"text/plain":text});
      if (id === request) report(I18N.t("tabp.copied"));
      return true;
    } catch {
      if (id === request && list.isConnected && !list.hidden) manualCopy(list,text);
      return false;
    }
  }
  scroll.addEventListener("keydown", e => {
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey &&
        e.key.toLowerCase() === "c" && getSelection()?.isCollapsed && !copyList.disabled) {
      e.preventDefault();
      copy();
    }
  });
  function check(name, value, update) {
    const label = add(cols, "label");
    const box = add(label, "input");
    box.type = "checkbox";
    box.checked = value;
    label.append(name);
    box.onchange = () => update(box.checked);
    return label;
  }
  function reorder(col, restore = false) {
    customSort = true;
    if (!restore) ascending = sort === col ? !ascending : true;
    sort = col;
    const values = col === 0 ? data.mz : data.y0 || data.y;
    const order = Array.from(body.rows);
    order.sort((a,b) => (values[a.dataset.j] - values[b.dataset.j]) * (ascending ? 1 : -1));
    for (const row of order) body.append(row);
    for (const h of headers.cells) h.removeAttribute("aria-sort");
    const header = headers.cells[col];
    header.setAttribute("aria-sort", ascending ? "ascending" : "descending");
    if (!restore) live.textContent = t("order", {name:header.textContent,order:t(ascending ? "asc":"desc")});
    if (!restore) scroll.scrollTop = 0;
  }
  function columns(names) {
    headers.replaceChildren();
    cols.replaceChildren();
    check(t("bars"), !list.classList.contains("sl-plain"), v => list.classList.toggle("sl-plain", !v));
    check(t("comma"), comma, v => { comma = v; });
    names.forEach((name, i) => {
      const th = add(headers, "th");
      th.scope = "col";
      if (candidate && i === names.length-1) th.dataset.candidate = "";
      if (i < 2) button(th, name, () => reorder(i)).setAttribute("aria-description", t("sort"));
      else th.textContent = name;
      if (i < 2) return;
      th.hidden = hidden.has(i);
      check(name, !th.hidden, show => {
        if (show) hidden.delete(i); else hidden.add(i);
        th.hidden = !show;
        for (const tr of body.rows) tr.cells[i].hidden = !show;
      });
    });
  }
  function select(source, j, reveal = true) {
    const row = source === data && data === p._a?.data?.[0]?.d ? rows.get(j) : null;
    if (row === active) return;
    if (active) active.querySelector("button").setAttribute("aria-pressed", "false");
    active = row;
    if (!row) return;
    row.querySelector("button").setAttribute("aria-pressed", "true");
    if (reveal && !list.hidden) row.scrollIntoView({block:"nearest",inline:"nearest"});
  }
  function mark(row) {
    if (!data || data !== p._a?.data?.[0]?.d) return;
    const j = Number(row.dataset.j);
    select(data,j,false);
    if (mode === "both") {
      const x = p._a.data[0];
      const h = p._a.tipOf({m:data.mz[j], y:data.y[j], y0:(data.y0 || data.y)[j], f:x.f, multi:x.multi, prec:x.prec});
      PEAKINFO.stick(p, {px:h.px, ...h.stick});
    }
  }
  body.onpointerover = e => {
    const tr = e.target.closest("tr");
    if (tr && !tr.contains(e.relatedTarget) && e.pointerType !== "touch") mark(tr);
  };
  body.onclick = e => {
    const tr = e.target.closest("tr");
    if (tr) mark(tr);
  };
  body.onfocusin = e => {
    if (anchor) anchor.tabIndex = -1;
    anchor = e.target;
    anchor.tabIndex = 0;
    mark(anchor.closest("tr"));
  };
  body.onkeydown = e => {
    if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey) return;
    const tr = e.target.closest("tr");
    const next = {ArrowDown:tr.nextElementSibling,ArrowUp:tr.previousElementSibling,
      Home:body.firstElementChild,End:body.lastElementChild}[e.key];
    if (next) { e.preventDefault(); next.querySelector("button").focus(); }
  };
  function sync() {
    if (mode === "plot") return;
    const x = p._a?.data?.[0];
    const focused = body.contains(document.activeElement);
    const same = data && data === x?.d;
    const key = same && active ? Number(active.dataset.j) : null;
    const focusKey = same && anchor ? Number(anchor.closest("tr").dataset.j) : null;
    data = x?.d;
    const result = data ? TABPICCHI.indexedRows(p) : {head:[], body:[], ix:[]};
    const names = result.head.slice();
    if (names.length) {
      names[2] = t("rel");
      if (candidate) names.push(t("candidate"));
    }
    const signature = JSON.stringify(names);
    if (schema !== signature) { columns(names); schema = signature; }
    const fragment = document.createDocumentFragment();
    rows.clear();
    active = anchor = null;
    result.body.forEach((line,i) => {
      const j = result.ix[i];
      const tr = add(fragment, "tr");
      tr.dataset.j = String(j);
      rows.set(j,tr);
      const th = add(tr, "th");
      th.scope = "row";
      const b = button(th,line[0],null);
      b.tabIndex = -1;
      b.setAttribute("aria-pressed","false");
      if (candidate) line.push(candidate(x,j) ?? "");
      for (let c=1; c<line.length; c++) {
        const td = add(tr,"td",line[c]);
        td.hidden = hidden.has(c);
        if (c === 2) td.style.setProperty("--relative", line[c]+"%");
      }
    });
    body.replaceChildren(fragment);
    if (headers.cells.length && customSort) reorder(sort, true);
    else if (headers.cells.length) {
      sort = p._tp.sort === "mz" ? 0 : 1;
      ascending = sort === 0;
      for (const th of headers.cells) th.removeAttribute("aria-sort");
      headers.cells[sort].setAttribute("aria-sort", ascending ? "ascending" : "descending");
    }
    const first = rows.get(focusKey) || body.firstElementChild;
    anchor = first?.querySelector("button");
    if (anchor) anchor.tabIndex = 0;
    copyList.disabled = !rows.size;
    copyAll.disabled = !data?.mz.length;
    count.textContent = rows.size ? I18N.t("tabp.rows",{n:rows.size}) : t("none");
    reference.textContent = rows.size ? t(p.zoom ? "zoom":"all") : "";
    if (key !== null) select(data,key);
    if (focused) (anchor || scroll).focus();
  }
  function setMode(next) {
    if (!modes.includes(next) || mode === next) return;
    mode = next;
    layout.dataset.spectrum = mode;
    plot.hidden = mode === "list";
    cols.hidden = list.hidden = mode === "plot";
    buttons.forEach((b,i) => b.setAttribute("aria-pressed", String(modes[i] === next)));
    PEAKINFO.stick(p,null);
    sync();
    onMode?.(mode);
  }
  setMode("plot");
  return {sync,select,setMode,copy,get mode(){return mode;}};
}
