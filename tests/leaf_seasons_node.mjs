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
