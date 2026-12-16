// @ts-check
// Preview only. The engine's table cells have display precision. Never use
// them as the numeric values of a saved integration or to infer its edges.
/** @typedef {{fileId:string,channel:string,transition:string,polarity:string,unit:string,
 * revision:number,status:string,a:number,b:number,origin:string}} Preview
 * @typedef {{preview:Preview, sample:{sha256:string,gone?:boolean}, revision:number,
 * manual:boolean,excluded:boolean,conflict:boolean, q1:number,q3:number|null,
 * rt:readonly number[]|Float64Array,y:readonly number[]|Float64Array}} Input
 * @typedef {{source:{sha256:string,gone?:boolean},revision:number,
 * baseline:"zero"|"edges",targets:readonly Input[]}} Selection */

const hash = (/** @type {string} */ id) => typeof id === "string" && /^[0-9a-f]{64}$/.test(id);
const revision = (/** @type {number} */ n) => Number.isSafeInteger(n) && n >= 0;
const mass = (/** @type {number} */ n) => Number.isFinite(n) && n > 0;

/** @param {Input} row */
function descriptor(row) {
  const {preview:p, sample, q1, q3} = row;
  if (p.status !== "ready" || !hash(p.fileId) || sample.sha256 !== p.fileId || sample.gone ||
      row.manual !== false || row.excluded !== false || row.conflict !== false ||
      !revision(p.revision) || p.revision !== row.revision ||
      ![p.channel,p.transition,p.polarity,p.unit].every(x => typeof x === "string" && x.trim()) ||
      !["applied","shifted"].includes(p.origin) || !Number.isFinite(p.a) || !Number.isFinite(p.b) ||
      p.a >= p.b || !mass(q1) || (q3 !== null && !mass(q3))) throw new Error("Invalid batch target");
  return Object.freeze({fileId:p.fileId, channel:p.channel, transition:p.transition, polarity:p.polarity,
    unit:p.unit, revision:p.revision, a:p.a, b:p.b, origin:p.origin, q1, q3});
}

/** @param {Pick<Input,"rt"|"y"|"q1"|"q3"> & {a:number,b:number}} input @param {Selection["baseline"]} baseline @param {AbortSignal} signal */
async function measure({rt,y,q1,q3,a,b}, baseline, signal) {
  if (rt.length !== y.length || rt.length < 2 || a < rt[0] || b > rt[rt.length-1])
    throw new RangeError("Missing target samples");
  for (let i = 0; i < rt.length; i++) {
    if (!Number.isFinite(rt[i]) || !Number.isFinite(y[i]) || (i && rt[i] <= rt[i-1]))
      throw new RangeError("Invalid target samples");
  }
  // One sample, one transition, one window. No follow, sums, source
  // measurements, arbitrary labels or filenames in this private CSV.
  const list = (/** @type {Input["rt"]} */ values) => Array.isArray(values) ? values : Array.from(values);
  const files = JSON.stringify([{name:"target.mzML", transitions:[{q1,q3,rt:list(rt),y:list(y)}]}]);
  const windows = JSON.stringify([{file:0,tr:0,a,b,baseline}]);
  const response = await fetch("api/mantraces", {method:"POST", signal,
    headers:{"content-type":"application/json"}, body:JSON.stringify({files,windows,sums:false})});
  if (!response.ok) throw new Error("Batch measurement failed");
  const lines = (await response.text()).trimEnd().split(/\r?\n/);
  const keys = lines[0].split(","), cells = (lines[1] || "").split(",");
  const get = (/** @type {string} */ key) => cells[keys.indexOf(key)];
  const valid = (/** @type {string} */ x) => !!x?.trim() && Number.isFinite(Number(x));
  const area = get("area"), snr = get("snr"), height = get("height"), apex = get("apex_rt_min");
  if (lines.length !== 2 || keys.length !== cells.length || get("file") !== "target.mzML" ||
      get("origin") !== "manual" || get("baseline") !== baseline ||
      ![area,height,apex,get("start_min"),get("end_min")].every(valid) ||
      Math.abs(+get("start_min") - a) > 0.000501 || Math.abs(+get("end_min") - b) > 0.000501 ||
      (snr !== "" && !valid(snr))) throw new Error("Invalid batch measurement");
  return Object.freeze({area, height, apex, snr:snr || null});
}

/** Read only selected ready rows from the live preview, bound by the caller
 * to their original sample and transition. Invalidate the selection on a
 * source edit. Revisions cover trace, acquisition and method changes. The
 * caller must revalidate again at commit time. No writes or partial results.
 * @param {() => Selection} read @param {AbortSignal} signal */
export async function measureBatch(read, signal) {
  signal.throwIfAborted();
  const {source,revision:rev,baseline,targets} = read(), sourceId = source.sha256;
  if (!hash(sourceId) || source.gone || !revision(rev) || !targets.length ||
      !["zero","edges"].includes(baseline)) throw new Error("Invalid batch selection");
  const jobs = targets.map(row => ({target:descriptor(row), sample:row.sample, rt:row.rt, y:row.y}));
  const first = jobs[0].target;
  if (new Set([sourceId,...jobs.map(j => j.target.fileId)]).size !== jobs.length + 1 ||
      jobs.some(({target:t}) => t.unit !== first.unit || t.transition !== first.transition ||
        t.polarity !== first.polarity || t.channel !== first.channel))
    throw new Error("Ambiguous or incompatible batch");
  const results = [];
  for (const job of jobs) {
    signal.throwIfAborted();
    const {target,rt,y} = job;
    const display = await measure({...target,rt,y},baseline,signal);
    results.push(Object.freeze({target,display}));
  }
  signal.throwIfAborted();
  const live = read();
  const byId = new Map(live.targets.map(row => [row.preview.fileId,row]));
  if (live.source !== source || source.gone || source.sha256 !== sourceId ||
      live.revision !== rev || live.baseline !== baseline || live.targets.length !== jobs.length ||
      jobs.some(({target,sample,rt,y}) => {
        const row = byId.get(target.fileId);
        return !row || row.sample !== sample || row.rt !== rt || row.y !== y ||
          JSON.stringify(descriptor(row)) !== JSON.stringify(target);
      })) throw new Error("Stale batch selection");
  signal.throwIfAborted();
  return Object.freeze({sourceId, revision:rev, baseline, rows:Object.freeze(results)});
}
