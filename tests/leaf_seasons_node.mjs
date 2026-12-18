import assert from "node:assert/strict";
import {season, specimen, drawIndex} from "../mzlab/web/leaf-guests.js";

assert.deepEqual(Array.from({length:12}, (_,m) => season(m)), [0,0,1,1,1,2,2,2,3,3,3,0]);
const art = new Set();
for (const [family,count] of [20,20,19,14].entries()) {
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
assert.equal(art.size,73);

// Snow crystals: twenty distinct Magono-Lee classes, each with a name, and every one drawn differently.
import {SNOW} from "../mzlab/web/leaf-snow.js";
import {nameOf} from "../mzlab/web/leaf-names.js";
assert.equal(new Set(SNOW).size, 20);
assert.ok(SNOW.every(c => /^(N|C|CP|P|S|R|I|G)\d[a-z]?$/.test(c)));
globalThis.window = {I18N: {t: k => "name of " + k}};
for (const [i, c] of SNOW.entries()) assert.equal(nameOf("snow-" + i), "name of leaf.snow." + c + " · " + c);
assert.equal(nameOf("flower-1"), "");
assert.equal(new Set(SNOW.map((_, i) => JSON.stringify(specimen(0, i)))).size, 20);
