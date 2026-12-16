// @ts-strict
// Only the notebook's batch targets need this lookup. The saved file position,
// label and transition id are not acquisition identities. Resolve each file
// independently so one unavailable sample cannot suppress another's windows.
/** @typedef {Record<string,any>} Bag */
const hash = (/** @type {string} */ s) => typeof s === "string" && /^[0-9a-f]{64}$/.test(s);

/** @param {Bag} it */
function valid(it) {
  const b = it.batch;
  return b?.version === 1 && hash(b.fileId) && hash(b.sourceId) && b.fileId !== b.sourceId &&
    Number.isSafeInteger(b.revision) && b.revision >= 0 && ["applied","shifted"].includes(b.origin) &&
    [b.channel,b.transition,b.polarity,b.unit].every(s => typeof s === "string" && s.trim()) &&
    Number.isFinite(b.q1) && b.q1 > 0 && (b.q3 === null || (Number.isFinite(b.q3) && b.q3 > 0)) &&
    Number.isFinite(it.a) && Number.isFinite(it.b) && it.a < it.b;
}

/** @param {Bag[]} files */
function owners(files) {
  /** @type {Map<string,number|null>} */
  const index = new Map();
  files.forEach((f,k) => {
    const id = typeof f.sha256 === "string" && f.sha256.toLowerCase();
    if (id && hash(id)) index.set(id,index.has(id) || f.gone || f.excluded ? null : k);
  });
  return index;
}

/** Include all siblings for the engine's ambiguity check, never their signals.
 * @param {Bag} sample @param {Bag[]} list */
function metadata(sample,list) {
  return JSON.stringify([{polarity:sample.polarity,
    transitions:list.map(({id,q1,q3,ce,dwell,intensity_unit,polarity}) =>
      ({id,q1,q3,ce,dwell,intensity_unit,polarity}))}],
  (_,v) => typeof v === "number" && !Number.isFinite(v) ? "invalid" : v);
}

/** @param {Bag} b */
const key = b => JSON.stringify([b.channel,b.transition,b.polarity,b.unit,b.q1,b.q3]);

/** @param {Bag[]} list @param {string} files */
async function identify(list, files) {
  const response = await fetch("api/mantraces", {method:"POST", headers:{"content-type":"application/json"},
    body:JSON.stringify({files,batch_identity:true})});
  if (!response.ok) throw new Error("Unavailable batch identity");
  const reply = await response.json();
  if (!Array.isArray(reply) || reply.length !== list.length) throw new Error("Incomplete batch identity");
  /** @type {Map<string,Bag|null>} */
  const matches = new Map();
  for (const [tr,t] of list.entries()) {
    const item = reply[tr];
    if (item?.file !== 0 || item.tr !== tr) throw new Error("Unexpected transition address");
    if (!item.identity || !Number.isSafeInteger(t.id) || t.id < 0) continue;
    const id = key({...item.identity,q1:t.q1,q3:t.q3 ?? null});
    matches.set(id,matches.has(id) ? null : t);
  }
  return matches;
}

/** @param {Bag} t @param {Bag} it */
function available(t,it) {
  const {rt,y} = t;
  if (!rt || !y || rt.length !== y.length || rt.length < 2 || it.a < rt[0] || it.b > rt[rt.length-1]) return false;
  for (let i = 0; i < rt.length; i++)
    if (!Number.isFinite(y[i]) || !Number.isFinite(rt[i]) || (i && rt[i] <= rt[i-1])) return false;
  return true;
}

/** Return replacements keyed by the saved record. Absence means unavailable,
 * never permission to fall back to an old slot. Leave unversioned legacy
 * integrations entirely to the original notebook reader.
 * @param {Bag[]} records @param {Bag[]} files @param {(k:number)=>Promise<Bag[]>} load */
export async function restoreBatchRecords(records,files,load) {
  const slots = owners(files);
  /** @type {Map<number,Bag[]>} */
  const jobs = new Map();
  for (const it of records) {
    if (!valid(it)) continue;
    const k = slots.get(it.batch.fileId);
    if (k == null) continue;
    const group = jobs.get(k) || [];
    group.push(it);
    jobs.set(k,group);
  }
  // getMrm provides raw signal arrays. Let the bounded trace cache release
  // each list as we go rather than pinning every sample until the last reply.
  const samples = files.map(f => ({sample:f,sha:f.sha256,polarity:f.polarity}));
  /** @type {Map<Bag,Bag>} */
  const result = new Map();
  for (const [k,group] of jobs) {
    try {
      const {sample} = samples[k], list = await load(k), data = metadata(sample,list);
      const matches = await identify(list,data);
      if (data !== metadata(sample,list)) continue;
      for (const it of group) {
        if (!valid(it) || slots.get(it.batch.fileId) !== k) continue;
        const t = matches.get(key(it.batch));
        if (t && available(t,it)) result.set(it,{...it,k,key:`m|${k}|${t.id}`});
      }
    } catch { /* Keep this sample offline on a failed lookup. */ }
  }
  const now = owners(files);
  for (const [it,{k}] of result) {
    const {sample,sha,polarity} = samples[k];
    if (files[k] !== sample || sha !== sample.sha256 || polarity !== sample.polarity ||
        now.get(it.batch.fileId) !== k) result.delete(it);
  }
  return result;
}
