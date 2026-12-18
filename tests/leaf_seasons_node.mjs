import assert from "node:assert/strict";
import {season, specimen, drawIndex} from "../mzlab/web/leaf-guests.js";

assert.deepEqual(Array.from({length:12}, (_,m) => season(m)), [0,0,1,1,1,2,2,2,3,3,3,0]);
const art = new Set();
for (const [family,count] of [20,20,20,20].entries()) {
  for (let i=0;i<count;i++) {
    const {blade,veins} = specimen(family,i);
    assert.ok(blade && veins && !/NaN|undefined|Infinity/.test(blade+veins));
    art.add(blade+veins);
  }
  let last = -1;
  for (let j=0;j<5;j++) {
    const seen = new Set();
    for (let k=0;k<20;k++) {
      const current = drawIndex(family,last);
      assert.ok(current >= 0 && current < 20 && current !== last);
      seen.add(current);
      last = current;
    }
    assert.equal(seen.size,20);
  }
}
assert.equal(art.size,80);

// Snow crystals: twenty distinct Magono-Lee classes, each with a name, and every one drawn differently.
import {SNOW} from "../mzlab/web/leaf-snow.js";
import {nameOf} from "../mzlab/web/leaf-names.js";
assert.equal(new Set(SNOW).size, 20);
assert.ok(SNOW.every(c => /^(N|C|CP|P|S|R|I|G)\d[a-z]?$/.test(c)));
globalThis.window = {I18N: {t: k => "name of " + k}};
for (const [i, c] of SNOW.entries()) assert.equal(nameOf("snow-" + i), "name of leaf.snow." + c + " · " + c);
assert.equal(nameOf("seed-99"), "");   // an id outside the table has no name
assert.equal(new Set(SNOW.map((_, i) => JSON.stringify(specimen(0, i)))).size, 20);

// Autumn leaves: twenty distinct species, none repeated, each with a scientific name and a common-name key.
import {LEAVES, leafOf} from "../mzlab/web/leaf-leaves.js";
assert.equal(new Set(LEAVES.map(l => l[0])).size, 20);
assert.ok(LEAVES.every(l => /^[A-Z][a-z]+ (× )?[a-z]+$/.test(l[0]) && l[2]));
assert.equal(new Set(LEAVES.map((_, i) => JSON.stringify(leafOf(i)))).size, 20);
for (const [i, l] of LEAVES.entries()) assert.equal(nameOf("leaf-" + i), "name of leaf.tree." + l[2] + " · " + l[0]);

// Spring flowers: twenty distinct species, each drawn differently and named.
import {FLOWERS, flowerOf} from "../mzlab/web/leaf-flowers.js";
assert.equal(new Set(FLOWERS.map(l => l[0])).size, 20);
assert.ok(FLOWERS.every(l => /^[A-Z][a-z]+ (× )?[a-z-]+$/.test(l[0]) && l[2]));
assert.equal(new Set(FLOWERS.map((_, i) => JSON.stringify(flowerOf(i)))).size, 20);
for (const [i, l] of FLOWERS.entries()) assert.equal(nameOf("flower-" + i), "name of leaf.flower." + l[2] + " · " + l[0]);

// Summer fruits and seeds: twenty distinct species, each with a scientific name and a common-name key.
import {SEEDS} from "../mzlab/web/leaf-seeds.js";
assert.equal(new Set(SEEDS.map(s => s[0])).size, 20);
assert.ok(SEEDS.every(s => /^[A-Z][a-z]+ [a-z-]+$/.test(s[0])));
for (const [i, s] of SEEDS.entries()) assert.equal(nameOf("seed-" + i), "name of leaf.seed." + s[2] + " · " + s[0]);
assert.equal(new Set(SEEDS.map((_, i) => JSON.stringify(specimen(2, i)))).size, 20);

// The first paint holds the first specimen of the season (inline script of index.html), so nothing changes when the app starts.
import {readFileSync} from "node:fs";
const html = readFileSync(new URL("../mzlab/web/index.html", import.meta.url), "utf8");
const inline = JSON.parse(/var A=(\[\[.*?\]\]),f=Math\.floor/s.exec(html)[1]);
for (let f = 0; f < 4; f++) {
  const a = specimen(f, 0);
  assert.deepEqual(inline[f], [a.blade, a.veins], "index.html first-paint specimen of family " + f + " is out of date");
}
assert.ok(html.includes('["snow-0","flower-0","seed-0","leaf-0"][f]'));
