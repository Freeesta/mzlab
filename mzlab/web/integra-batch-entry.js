// @ts-check
import { prepareBatchPlan } from "./integra-batch-plan.js";
import { previewLiveBatch } from "./integra-batch-live.js";

const t = (/** @type {string} */ key, /** @type {Record<string,string>} */ args = {}) => I18N.t(key, args);
// A revision is valid only for one verified preview.
let revision = 0;

/** @typedef {{panel:any, ks:number[], files:any[], view:()=>boolean, tr:number, key:string, label:string,
 * window:{file:number,tr:number,a:number,b:number,baseline:string}, editing:(key:string)=>boolean, protectedKey:(key:string)=>boolean}} Context */

/** @param {{p:any, it:any, k:number, tr:number}} rec
 * @param {(it:any) => string} followKey @param {(it:any) => any} baseOf @param {string} label */
export async function openBatch({p, it, k, tr}, followKey, baseOf, label) {
  const shown = () => new Set(/** @type {number[]} */ ((p._a?.sr || []).map(s => s.k)));
  const keys = shown();
  if (!keys.delete(k) || !keys.size) return;
  const ks = [k, ...keys], files = ks.map(i => E.files[i]), sig = followKey(it);
  const hashes = files.map(f => f?.sha256);
  // Capture edits before even the first asynchronous trace lookup. A second
  // edit of an already protected window would leave the manual flag unchanged.
  const windows = () => JSON.stringify(E.panels.map(panel => [panel._cmp?.ref?.key,
    panel.ints?.filter(i => (keys.has(i.k) || i.k === k) && i.key?.startsWith("m|"))
      .map(i => [i.id, followKey(i), i.splits, i.nz, i.corr, i.peakHistory])]));
  const original = windows();
  const view = () => {
    const current = shown();
    return E.panels.includes(p) && p.ints?.includes(it) && !it.splits?.length && followKey(it) === sig && windows() === original &&
      current.size === ks.length && files.every((f, i) => f && !f.gone && f.sha256 === hashes[i] && E.files[ks[i]] === f && current.has(ks[i]));
  };
  if (view()) await showPreview({panel:p, ks, files, view, tr, key:it.key, label,
    window:{file:0, tr, a:Math.min(it.a,it.b), b:Math.max(it.a,it.b), ...baseOf(it)},
    editing:key => E.panels.some(panel => panel._cmp?.ref?.key === key),
    protectedKey:key => E.panels.some(panel => panel?.ints?.some(i => i.key === key && i !== it))});
}

/** Retain exact values only for the mass pair that can pass identity checks.
 * An array reference or sum alone misses in-place, intensity-preserving edits.
 * @param {any[][]} lists @param {any} source */
function watchSignals(lists, source) {
  const checks = lists.flatMap(list => list.flatMap((t,j) => {
    if (t.q1 !== source.q1 || (t.q3 ?? null) !== (source.q3 ?? null)) return [];
    const {rt, y} = t, times = Float64Array.from(rt), values = Float64Array.from(y);
    return () => list[j] === t && t.rt === rt && t.y === y && times.length === rt.length && values.length === y.length &&
      times.every((x,i) => x === rt[i]) && values.every((x,i) => x === y[i]);
  }));
  return () => checks.every(check => check());
}

// Notebook restore resolves digests across the entire session, including
// hidden and offline files that were not sent to manfollow.
function duplicateDigests() {
  const seen = new Set(), duplicates = new Set();
  for (const f of E.files) {
    if (typeof f?.sha256 !== "string" || !f.sha256) continue;
    const id = f.sha256.toLowerCase();
    if (seen.has(id)) duplicates.add(id);
    seen.add(id);
  }
  return duplicates;
}

/** Show each worker-identified target, even when it differs from the source.
 * @param {{channel:string, polarity:string, status:string, origin?:unknown}} row
 * @param {{q1:number,q3?:number|null,intensity_unit?:string}|undefined} target
 * @param {string|undefined} sourceUnit */
function targetDetails(row, target, sourceUnit) {
  const status = !target ? "missing" : !sourceUnit || !target.intensity_unit ? "unknown" :
    row.status === "ready" && row.origin === "shifted" ? "shift" : row.status;
  if (!row.channel || !target) return {status, channel:"–"};
  const masses = target.q3 == null ? String(target.q1) : `${target.q1} > ${target.q3}`;
  return {status, channel:`${row.channel} ${row.polarity} ${masses}`};
}

/** Let manfollow select the target transition in each file. Its address is only
 * a candidate: the identity worker independently validates all siblings.
 * @param {Context} ctx @param {AbortSignal} signal */
async function preview(ctx, signal) {
  const {ks, files, view, tr, key} = ctx;
  const lists = await Promise.all(ks.map(k => getMrm(k)));
  signal.throwIfAborted();
  if (!view() || !lists[0][tr] || key !== `m|${ks[0]}|${lists[0][tr]?.id}`) throw new Error("Stale source");
  // The follow reply uses positions. Reject changed identities, including
  // siblings that could make a formerly unique transition ambiguous.
  const signature = () => JSON.stringify(lists.map((list,i) => [files[i].polarity, !!files[i].excluded,
    list.map(({id,q1,q3,ce,dwell,intensity_unit,polarity}) => [id,q1,q3,ce,dwell,intensity_unit,polarity])]));
  const initial = signature(), currentSignals = watchSignals(lists, lists[0][tr]), version = ++revision;
  const response = await fetch(`api/manfollow?k=${ks.join(",")}&w=${encodeURIComponent(JSON.stringify(ctx.window))}`, {signal});
  if (!response.ok) throw new Error("Window lookup failed");
  const replies = await response.json();
  signal.throwIfAborted();
  if (!view() || !Array.isArray(replies)) throw new Error("Stale preview");
  const indices = [tr];
  for (const row of replies) {
    if (!Number.isInteger(row.file) || row.file <= 0 || row.file >= files.length ||
        !Number.isInteger(row.tr) || !lists[row.file][row.tr] || indices[row.file] != null)
      throw new Error("Invalid window address");
    indices[row.file] = row.tr;
  }
  const read = () => {
    signal.throwIfAborted();
    if (!view() || initial !== signature() || !currentSignals()) throw new Error("Stale selection");
    return files.map((sample, i) => ({
      sample, transitions:lists[i], tr:indices[i] ?? -1, revision:version,
      conflict:indices[i] != null && (ctx.editing(`m|${ks[i]}|${lists[i][indices[i]].id}`) ||
        lists[i].some((t,j) => j !== indices[i] && t.id === lists[i][indices[i]].id)),
      manual:i > 0 && ctx.protectedKey(`m|${ks[i]}|${lists[i][indices[i]]?.id}`), excluded:!!sample.excluded,
    }));
  };
  const verified = await previewLiveBatch(read, async () => replies, signal);
  const duplicates = duplicateDigests();
  const rows = verified.map(row => row.status === "ready" &&
    (duplicates.has(files[0].sha256.toLowerCase()) || duplicates.has(row.fileId))
    ? {...row, status:"ambiguous"} : row);
  const live = read();
  const baseline = ctx.window.baseline;
  const selected = rows.flatMap((row,j) => {
    if (row.status !== "ready") return [];
    if (!("a" in row) || !("b" in row) || !("origin" in row) ||
        typeof row.a !== "number" || typeof row.b !== "number" || typeof row.origin !== "string" ||
        !Number.isFinite(row.a) || !Number.isFinite(row.b) || row.a >= row.b)
      throw new Error("Invalid preview window");
    return [{preview:{...row, a:row.a, b:row.b, origin:row.origin}, i:j+1}];
  });
  const windows = new Map(selected.map(({i,preview}) => [i,preview]));
  const values = new Map();
  let apply;
  if (selected.length && (baseline === "edges" || baseline === "zero")) {
    // Use the raw samples of the worker-verified transition, never the
    // plotted series, source area or values embedded in the follow reply.
    const result = await prepareBatchPlan(() => {
      const current = read();
      return {source:files[0], revision:current[0].revision, baseline, targets:selected.map(({preview,i}) => {
        const item = current[i], trace = lists[i][item.tr];
        return {...item, preview, rt:trace.rt, y:trace.y, q1:trace.q1, q3:trace.q3 ?? null};
      })};
    }, signal);
    for (const {target,display} of result.measured.rows) values.set(target.fileId,display);
    const ids = lists.map((list,i) => list[indices[i]]?.id);
    apply = () => commitBatch(ctx, result, selected.map(row => row.i), ids, [...values.keys()]);
  }
  if (read().some((row,i) => row.manual !== live[i].manual)) throw new Error("Stale preview");
  const sourceUnit = lists[0][tr].intensity_unit, labels = reasons();
  const data = rows.map((row, j) => {
    const i = j + 1, {status, channel} = targetDetails(row, lists[i][indices[i]], sourceUnit);
    const matched = windows.get(i);
    const bounds = matched ? [matched.a.toFixed(3), matched.b.toFixed(3)] : ["–","–"];
    const display = row.status === "ready" ? values.get(row.fileId) : null;
    const cells = values.size ? [display?.area ?? "–",display?.snr ?? "–"] : [];
    return [files[i].label || files[i].file, channel, row.unit || "–",
      ...bounds, ...cells, row.status === "ready" && !display ? t("canali.batch.bounds") : labels[status] || t("canali.batch.invalid")];
  });
  return {data, count:values.size, apply};
}

/** @param {Context} ctx @param {Awaited<ReturnType<typeof prepareBatchPlan>>} result
 * @param {number[]} positions @param {string[]} ids @param {string[]} fileIds */
function commitBatch(ctx, result, positions, ids, fileIds) {
  const {ks, files} = ctx;
  const plan = result.stage({approved:true, fileIds});
  const duplicates = duplicateDigests();
  if (duplicates.has(plan.sourceId) || plan.windows.some(w => duplicates.has(w.fileId)))
    throw new Error("Ambiguous acquisition");
  const p = ctx.panel;
  // Resolve every destination before recording history. Never propagate
  // to qualifier panels or inherit the current baseline preferences.
  const records = plan.windows.map((w,j) => {
    const i = positions[j], k = ks[i], f = files[i];
    const key = `m|${k}|${ids[i]}`;
    const series = p._a.sr.filter(s => s.k === k && s.key === key);
    if (series.length !== 1 || f.sha256 !== w.fileId || ctx.protectedKey(key))
      throw new Error("Stale destination");
    const s = series[0], {a,b,...identity} = w;
    return {id:E.seq + j, k, key, a, b, name:s.name, ion:s.ion || s.name, file:f.label || "",
      time:f.time, panel:p.title, bm:plan.baseline, batch:{version:1, sourceId:plan.sourceId, ...identity}};
  });
  const next = [...p.ints, ...records];
  pushIh(p);
  E.seq += records.length;
  p.ints = next;
}

const reasons = () => /** @type {Record<string,string>} */ ({
  missing:t("canali.batch.missing"), unknown:t("canali.batch.unknown"), manual:t("canali.batch.manual"),
  incompatible:t("canali.batch.incompatible"), stale:t("canali.batch.stale"), conflict:t("canali.batch.conflict"),
  ambiguous:t("canali.batch.ambiguous"), excluded:t("canali.batch.excluded"), ready:t("canali.batch.ready"),
  shift:t("canali.batch.shift"), no_peak:t("canali.manint.org.nopeak"), too_far:t("canali.manint.org.toofar"),
});

/** @param {Context} ctx */
async function showPreview(ctx) {
  if (document.getElementById("batch-preview")) return;
  const d = document.createElement("dialog"), title = document.createElement("h3"), content = document.createElement("div");
  const close = document.createElement("button"), header = document.createElement("div"), abort = new AbortController();
  d.id = "batch-preview"; d.className = "tdati"; d.setAttribute("aria-labelledby","batch-heading");
  title.id = "batch-heading"; title.textContent = t("canali.batch.title", {ch:ctx.label, s:ctx.files[0].label || ctx.files[0].file});
  close.type = "button"; close.className = "x"; close.textContent = "×"; close.setAttribute("aria-label", t("common.close"));
  close.onclick = () => d.close();
  header.className = "td-hd"; header.append(title,close);
  content.setAttribute("aria-live","polite"); content.textContent = t("canali.batch.loading");
  d.append(header,content); document.body.append(d);
  d.onclose = () => { abort.abort(); d.remove(); };
  d.oncancel = () => abort.abort();
  d.showModal();
  try {
    const {data:rows, count, apply} = await preview(ctx, abort.signal);
    if (!d.open || abort.signal.aborted) return;
    const table = document.createElement("table"), head = table.createTHead().insertRow(), body = table.createTBody();
    for (const label of [t("canali.manint.h.sample"),t("canali.manint.h.channel"),t("canali.batch.unit"),
      t("canali.manint.h.start"),t("canali.manint.h.end"),
      ...(count ? [t("canali.batch.area"), t("canali.manint.h.snr")] : []),t("canali.batch.status")]) {
      const th = document.createElement("th"); th.scope = "col"; th.textContent = label; head.append(th);
    }
    for (const fields of rows) {
      const row = body.insertRow();
      for (const field of fields) row.insertCell().textContent = field;
    }
    if (apply && count) {
      const confirm = document.createElement("button");
      confirm.type = "button"; confirm.dataset.batchApply = "";
      confirm.textContent = t("canali.batch.apply", {n:String(count)});
      confirm.onclick = () => {
        if (confirm.disabled || !d.open || abort.signal.aborted) return;
        confirm.disabled = true;
        try { apply(); } catch {
          confirm.remove(); content.textContent = t("canali.batch.stale"); close.focus(); return;
        }
        d.close();
        draw(ctx.panel); uiSave();
      };
      close.before(confirm);
    }
    content.className = "td-sc"; content.tabIndex = 0; content.replaceChildren(table);
  } catch {
    if (d.open) content.textContent = t("canali.batch.error");
  }
}
