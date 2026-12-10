// lettori-modulo.js with a fake Worker: Cancel of one conversion ends only that one; the other request is asked again of the new worker and answers.
import assert from "node:assert/strict";
import { fileURLToPath, pathToFileURL } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const workers = [];
class FakeWorker {
  constructor() { this.log = []; this.terminated = false; workers.push(this); }
  postMessage(m) { this.log.push(m); }
  terminate() { this.terminated = true; }
  reply(m) { this.onmessage({ data: m }); }
}
Object.assign(globalThis, { Worker: FakeWorker, window: globalThis});
Object.defineProperty(globalThis, "navigator", { value: { storage: { getDirectory: () => Promise.reject(new Error("no opfs")) } }, configurable: true });
const { default: MOD } = await import(pathToFileURL(path.join(root, "mzlab/web/lettori-modulo.js")).href);
const until = async f => { for (let i = 0; i < 400 && !f(); i++) await new Promise(r => setTimeout(r, 5)); assert.ok(f(), "timeout"); };
const members = [{ name: "a.d", blob: new Blob(["x"]) }];

const ac = new AbortController();
const keep = MOD.probe("agilent", members);
const conv = MOD.toMzml("agilent", members, 0, "x.mzML", undefined, ac.signal).then(() => "done", e => e && e.cancelled ? "cancelled" : "other");
const w1 = workers[0];
await until(() => w1.log.some(m => m.op === "toMzml") && w1.log.some(m => m.op === "probe"));
ac.abort();
assert.equal(await conv, "cancelled");
assert.ok(w1.terminated);
const w2 = workers[1];
await until(() => w2 && w2.log.some(m => m.op === "probe"));
const again = w2.log.find(m => m.op === "probe");
assert.equal(again.id, w1.log.find(m => m.op === "probe").id);
w2.reply({ id: again.id, info: { ok: 1 } });
assert.deepEqual(await keep, { ok: 1 });
console.log("ok");
process.exit(0);
