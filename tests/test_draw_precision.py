"""Draw precision follows the active analyzer and MS level. Only displayed text is rounded."""
import subprocess
from pathlib import Path

MODULE = Path(__file__).resolve().parents[1] / "mzlab/web/disegno-precisione.js"


def run_node(body):
    script = r"""
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
globalThis.ESP = Object.freeze({ms2:"ms2"});
const module = readFileSync(process.argv[1], "utf8");
const { drawPrecision, readPrecision, savePrecision, formatDrawMass } =
  await import("data:text/javascript," + encodeURIComponent(module));
const qqq = Object.freeze({an:"TQMS", hr:false, dec:1, unit:"Da"});
const trap = Object.freeze({an:"ITMS", hr:false, dec:2});
const hr = Object.freeze({an:"FTMS", hr:true, dec:5});
const files = Object.freeze([Object.freeze({lv:1,prof1:hr,prof2:trap}), Object.freeze({lv:1,prof1:qqq})]);
const state = (cur, active=null, panels=active ? [active] : []) => ({files, cur, active, panels});
""" + body
    subprocess.run(["node", "--input-type=module", "-e", script, str(MODULE)], check=True)


def test_auto_follows_active_source_and_ms_level():
    run_node(r"""
const active = (cur, panel, panels) => drawPrecision(state(cur, panel, panels));
assert.equal(active(0).decimals, 4);
assert.equal(active(1).decimals, 0);
assert.deepEqual(active(1,{type:"spec",k:0,level:2}),
    {index:0, level:2, source:"trap", automatic:2, decimals:2, nominal:false});
assert.equal(active(0,{type:"spec",k:1,level:1}).decimals, 0);
assert.equal(active(0,{type:"spec",k:0,level:3}).decimals, 2);
assert.equal(active(0,{type:"spec",k:1,level:1},[]).decimals, 4);
assert.equal(active(1,{type:"chrom",flv:1,_a:{sr:[{k:0},{k:1}]}}).decimals, 0);
assert.equal(active(1,{type:"chrom",flv:2,_a:{sr:[{k:0}]}}).decimals, 2);
assert.equal(drawPrecision({...state(0),files:[{kind:"ms2",prof2:trap}]}).decimals, 2);
""")


def test_auto_never_infers_qqq_from_a_generic_low_resolution_profile():
    run_node(r"""
for (const file of [undefined, {}, {gone:true,prof1:qqq}, {lv:2,prof1:qqq},
                    {prof1:{...qqq,an:"?"}}, {prof1:{...qqq,an:"SQMS"}}, {prof1:{hr:false}}]) {
  const p = drawPrecision({...state(0),files:file ? [file] : []});
  assert.equal(p.decimals, 4);
  assert.equal(p.source, "unknown");
}
for (const an of ["TOFMS","?"]) {
  const p = drawPrecision({...state(0),files:[{prof1:{hr:true,an}}]});
  assert.equal(p.decimals, 4);
  assert.equal(p.source, "hr");
}
""")


def test_manual_override_and_legacy_notebook_round_trip():
    run_node(r"""
assert.equal(readPrecision(0), "nominal");
assert.equal(readPrecision(4), "4");
assert.equal(savePrecision("2"), 2);
for (const invalid of [undefined,null,-1,6,1.5,"",false,[4]]) assert.equal(readPrecision(invalid), "auto");
for (const mode of ["auto","nominal","0","1","2","3","4","5"]) {
  const restored = readPrecision(savePrecision(mode));
  assert.equal(restored, mode);
  for (const i of [0,1]) {
    const p = drawPrecision(state(i), restored);
    assert.equal(p.automatic, i === 0 ? 4 : 0);
    assert.equal(p.decimals, mode === "auto" ? p.automatic : mode === "nominal" ? 0 : Number(mode));
  }
}
""")


def test_rounded_exact_mass_differs_from_nominal_and_ions_keep_mz():
    run_node(r"""
const d = Object.freeze({q:0, mass:492.563402, nominal:492, mz:null});
const ion = Object.freeze({...d,q:2,mz:246.281102});
const render = (mode,data=d) => formatDrawMass(data,drawPrecision(state(1),mode),(n,k) => Number(n.toFixed(k)));
assert.equal(render("auto"), "493");
assert.equal(render("0"), "493");
assert.equal(render("nominal"), "492");
assert.equal(render("5"), "492.56340");
assert.equal(render("nominal",ion), "246");
assert.equal(render("5",ion), "246.28110");
assert.equal(render("2",{...ion,mz:null}), "");
""")
