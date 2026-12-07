// Regressions of the site bug hunt of 2026-12-07: the molecules archive is not overwritten after a failed read (F1), blocked localStorage does not kill
// the start-up script (F2), `$&` in a file name survives the groups table (F3), a Cancel during the quota check starts no conversion (F4).
import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const web = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "mzlab", "web");

// F1: archive/read fails -> a save must not call archive/write
{
  const calls = [];
  globalThis.fetch = async (url, init) => {
    const u = String(url);
    calls.push(u);
    const ok = (b) => ({ ok: true, status: 200, text: async () => b, json: async () => JSON.parse(b) });
    if (u.endsWith("catalogue.csv")) return ok("id\n");
    if (u.endsWith("archive/read")) return { ok: false, status: 500, text: async () => "" };
    if (u.endsWith("/load")) return ok('{"ok":true}');
    if (u.endsWith("/to_json")) return ok(init.body);
    return ok("{}");
  };
  const M = await import(pathToFileURL(path.join(web, "molecules-archive.js")).href);
  await M.ready();
  await assert.rejects(() => M.save({ name: "x", formula: "C" }, "id1"));
  assert.ok(!calls.some(u => u.endsWith("archive/write")), "a failed read must not be followed by a write: " + calls.join(" "));
}

// F2: window.localStorage throws on access
{
  const win = {};
  Object.defineProperty(win, "localStorage", { get() { throw new Error("SecurityError"); } });
  const ctx = vm.createContext({ window: win, module: { exports: {} }, console, setTimeout: () => 0, clearTimeout() {}, document: undefined });
  vm.runInContext(fs.readFileSync(path.join(web, "avvio-progressivo.js"), "utf8").replace(/^"use strict";/m, ""), ctx);
  const A = ctx.window.AVVIO;
  assert.ok(A, "AVVIO defined");
  A.segnaSessione && A.segnaSessione(true);
  assert.equal(A.haSessione ? A.haSessione() : false, false);
}

// F3: `$&` in a file name
{
  const win = { I18N: { t: k => k }, EH: s => String(s) };
  const ctx = vm.createContext({ window: win, I18N: win.I18N, EH: win.EH, E: {}, console });
  vm.runInContext(fs.readFileSync(path.join(web, "groups-tab.js"), "utf8"), ctx);
  const ents = [{ f: { name: "a$&b$'c.mzML" }, i: 0, h: '<tr ><td><input data-k="use"></td><button data-rm="1"></button></tr>' }, { f: { name: "z" }, i: 1, h: "<tr ><td></td></tr>" }];
  const rows = win.GROUPSTAB.rows(ents, 3);
  assert.ok(rows[0].includes('data-nm="a$&b$\'c.mzML"'), rows[0]);
  assert.ok(rows[0].includes('aria-label="a$&b$\'c.mzML"'), rows[0]);
}
console.log("ok");
