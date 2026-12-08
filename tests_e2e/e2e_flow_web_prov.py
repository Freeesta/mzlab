"""Flow «This browser» prov/1 and run-report/2 (flow-web-prov.js, `record_prov` and `record_run_report` of the engine, `flow_job_meta`): over the five demo full-scan files the browser writes the record of the run of the base chain (index, detection, alignment, gap filling)
that `mzlab-cli flow run` writes of the same plan, apart from the declared fields (times, memory peak, who ran it, reused or not); the files are kept in OPFS and the Report view opens the run-report/2. Builds the site and the .wasm of mzFinder (needs cargo,
wasm-bindgen and python3: SKIP without). Run from the repo root: python3 tests_e2e/e2e_flow_web_prov.py"""
import json, os, shutil, subprocess, sys, tempfile, threading, urllib.request
from pathlib import Path
from playwright.sync_api import sync_playwright
HERE = Path(__file__).resolve().parent; ROOT = HERE.parent
sys.path.insert(0, str(ROOT / "tools")); sys.path.insert(0, str(HERE)); import lib  # noqa: F401  (patches wait_for_function for the CSP)

import versione   # the release version the browser and the CLI write into the plan
steps = []
def step(name, fn):
    try: fn(); steps.append((name, "ok"))
    except Exception as e: steps.append((name, "FAIL " + str(e)[:900]))

if not (shutil.which("cargo") and shutil.which("wasm-bindgen")):
    print("SKIP cargo and wasm-bindgen are needed to build crates/mzlab-feat-wasm"); sys.exit(0)

# the demo files under names that sort like the plan: the browser lists the indexes of OPFS by name, `flow run` takes the order of the plan
NAMES = ["FullScan_t00", "FullScan_t05", "FullScan_t10", "FullScan_t15", "FullScan_t30"]
TIMES = [0, 5, 10, 15, 30]
PLAN = {"format": "mzflow/2", "program": {"name": "mzLab", "version": versione.versioni()["Cargo.toml"]}, "inputs": [{"name": n + ".mzML", "sha256": "", "type": "raw"} for n in NAMES],
        "steps": [{"id": "idx", "step": "index.mzidx@1", "in": {"source": ["file:" + n + ".mzML" for n in NAMES]}},
                  {"id": "det", "step": "features.detect@1", "in": {"index": ["idx.index"]}},
                  {"id": "ali", "step": "features.align@1", "in": {"peaks": ["det.peaks"]}},
                  {"id": "gap", "step": "features.gapfill@1", "in": {"table": "ali.table", "index": ["idx.index"]}}]}

tmp = Path(tempfile.mkdtemp(prefix="flow_web_export_"))
site = tmp / "site"; env = dict(os.environ, RUNNER_TEMP=str(tmp / "rt"))
subprocess.run([sys.executable, str(ROOT / "tools" / "build_site.py"), "--out", str(site)], check=True)
from lib_sito import add_wasm; add_wasm(site)
from lib import build_feat; build_feat(site / "static", env)
run = tmp / "run"; run.mkdir()
for n, t in zip(NAMES, TIMES): shutil.copy2(ROOT / "mzlab" / "web" / "esempi" / ("FullScan-%dmin.mzML" % t), run / (n + ".mzML"))
(run / "plan.json").write_text(json.dumps(PLAN))
subprocess.run(["cargo", "run", "--release", "-q", "-p", "mzlab-cli", "--", "flow", "run", str(run / "plan.json"), "--in", str(run), "--out", str(run / "out"), "--budget-mb", "192"], cwd=ROOT, check=True, capture_output=True)
print("native outputs:", sorted(x.name for x in (run / "out").iterdir() if not x.name.endswith(".mzidx")))
data = site / "static" / "dati_flow_prov"; data.mkdir()
for n in NAMES: shutil.copy2(run / "out" / ("idx-" + n + ".mzidx"), data / (n + ".mzidx"))
# a synthetic .wiff whose data file is cut at two thirds, indexed by `flow run`: the index keeps what its read lost (`source.lost`), the step of flowrun/1 says it
cut, CUT = run / "cut", None
if subprocess.run([sys.executable, str(ROOT / "tools" / "wiff_grande.py"), str(cut / "in"), "--name", "c", "--samples", "1", "--scans", "12", "--points", "40"], capture_output=True).returncode == 0:
    sc = cut / "in" / "c.wiff.scan"; b = sc.read_bytes(); sc.write_bytes(b[: len(b) * 2 // 3])
    (cut / "plan.json").write_text(json.dumps({"format": "mzflow/2", "inputs": [{"name": "c.wiff@1", "type": "raw"}], "steps": [
        {"id": "imp", "step": "import.raw@1", "in": {"files": ["file:c.wiff@1"]}}, {"id": "idx", "step": "index.mzidx@1", "in": {"source": ["imp.raw"]}}]}))
    o = subprocess.run(["cargo", "run", "--release", "-q", "-p", "mzlab-cli", "--", "flow", "run", str(cut / "plan.json"), "--in", str(cut / "in"), "--out", str(cut / "out"), "--json"], cwd=ROOT, check=True, capture_output=True, text=True)
    CUT = next(x for x in json.loads(o.stdout)["steps"] if x["instance"] == "idx")
    shutil.copy2(cut / "out" / "idx-c-1.mzidx", data / "cut.mzidx")

PUT = """async (names) => {
  let d = await navigator.storage.getDirectory();
  for (const p of ["mzlab", "idx"]) d = await d.getDirectoryHandle(p, { create: true });
  for (const n of names) { const w = await (await d.getFileHandle(n + ".mzidx", { create: true })).createWritable(); await (await fetch("static/dati_flow_prov/" + n + ".mzidx")).body.pipeTo(w); }
}"""
RUN = """async (plan) => {
  const S = document.querySelector('.flx-list').__flow;
  window.MZLAB_RUST.budgetMb = 192;
  S.plan.inputs = JSON.parse(JSON.stringify(plan.inputs.slice(0, 1))); S.plan.steps = JSON.parse(JSON.stringify(plan.steps)); S.plan.steps[0].in.source = S.plan.steps[0].in.source.slice(0, 1);
  const late = new Promise((_, no) => setTimeout(() => no(new Error("the run took more than 240 s")), 240000));
  try { const r = await Promise.race([FLOW.runners.web.run(S), late]); return { record: r.record }; }
  catch (e) { return { err: { key: e.key, params: e.params, msg: String(e && e.message || e) } }; }
}"""
KEPT = """async () => {
  const d = await (await (await navigator.storage.getDirectory()).getDirectoryHandle('mzlab')).getDirectoryHandle('flow'), out = {};
  for (const n of ['prov.json', 'report.json']) out[n] = await (await (await d.getFileHandle(n)).getFile()).text();
  out.alone = await (async () => { try { await d.getFileHandle('alone.mzfeat'); return true; } catch (_) { return false; } })();
  out.report = await (await FLOW.lastRunReport()).text();
  return out;
}"""
# what the facts worker of the record (worker-flow-web.js, op `source`) reads of the index of the cut file, put in OPFS
SOURCE = """async () => {
  let d = await navigator.storage.getDirectory();
  for (const p of ["mzlab", "prova"]) d = await d.getDirectoryHandle(p, { create: true });
  const w0 = await (await d.getFileHandle("cut.mzidx", { create: true })).createWritable(); await (await fetch("static/dati_flow_prov/cut.mzidx")).body.pipeTo(w0);
  const p = await FLOW.runners.web.kit.getPool(), w = new Worker(new URL("mzfinder/lazy/worker-flow-web.js", QTOOLS.ctx.base), { type: "module" });
  try {
    return await new Promise((ok, no) => { w.onmessage = ev => ev.data.error ? no(new Error(ev.data.error.text)) : ok(JSON.parse(ev.data.json)); w.postMessage({ id: 1, wasm: p.featWasm, op: "source", paths: ["mzlab/prova/cut.mzidx"] }); });
  } finally { w.terminate(); await d.removeEntry("cut.mzidx"); }
}"""
# the record of a run whose alignment failed: the jobs as the scheduler reports them (the gap filling blocked after it)
FAILED = """async () => {
  const x = FLOW.live.state(), items = x.plan.inputs.map(i => i.name);
  const jobs = [...items.map(item => ({ instance: "idx", item, state: "reused" })), ...items.map(item => ({ instance: "det", item, state: "reused" })),
    { instance: "ali", item: null, state: "error", error_key: "err.flow.align.polarity", params: { positive: items[0], negative: "b.mzML" } }, { instance: "gap", item: null, state: "blocked" }];
  const r = await FLOW.webProv.record(x, jobs);
  const d = await (await (await navigator.storage.getDirectory()).getDirectoryHandle('mzlab')).getDirectoryHandle('flow');
  return r && { prov: r.prov, kept: await (await (await d.getFileHandle('prov.json')).getFile()).text() };
}"""
# the fields of a record that differ by nature between the two runs: times, the memory peak, who ran it and whether the step was reused
def diff(a, b, path=""):
    if isinstance(a, dict) and isinstance(b, dict):
        return [d for k in sorted(set(a) | set(b)) for d in diff(a.get(k, "<missing>"), b.get(k, "<missing>"), path + "/" + k)][:12]
    if isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        return [d for i, (x, y) in enumerate(zip(a, b)) for d in diff(x, y, path + "/" + str(i))][:12]
    return [] if a == b else [(path, a, b)]
BLANK = {"ms", "total_ms", "heap_peak_bytes", "cached", "reused", "platform", "version", "commit"}
# who ran it (prov/1 `agent`, run-report/2 `engine`): the platform (x86_64-linux / wasm32), the executables hashed (the native binary only) and the build identity
# (`rustc`, `cargo_lock_sha256`: the site's .wasm is built with it, tools/prepara_sito.py `build_env`; the `cargo run` below shares a cached target folder with the other tests, so it is not)
AGENT_BLANK = {"target", "modules", "rustc", "cargo_lock_sha256"}
def blank(v):
    if isinstance(v, dict): return {k: ("ok" if k == "status" and x == "cached" else blank({a: b for a, b in x.items() if a not in AGENT_BLANK} if k in ("agent", "engine") and isinstance(x, dict) else x)) for k, x in v.items() if k not in BLANK}
    if isinstance(v, list): return [blank(x) for x in v]
    return v
def native(path):
    """The native record with the one member only the CLI writes (flow_run.rs `prov_text`: the page's record has no `citation`): checked, then taken out."""
    rec = json.loads(Path(path).read_text())
    if "prov" in str(rec.get("schema", "")):
        cit = rec.pop("citation", None); assert isinstance(cit, str) and "mzLab" in cit and "https://github.com/" in cit, ("the native prov/1 has no citation", cit)
    return rec
PORT = lib.free_port()
srv = subprocess.Popen([sys.executable, str(HERE / "servi.py"), str(PORT), str(site)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
errs = []
URL = f"http://127.0.0.1:{PORT}/"
for _ in range(100):
    try: urllib.request.urlopen(URL, timeout=2); break
    except OSError: threading.Event().wait(0.2)
try:
    with sync_playwright() as p:
        b = p.chromium.launch(); pg = b.new_context(viewport={"width": 1280, "height": 900}, reduced_motion="reduce").new_page()
        pg.add_init_script("try{localStorage.setItem('mzlab.tour.lr',JSON.stringify({state:'skipped'}));localStorage.setItem('mzlab.bar.hint','1');localStorage.setItem('mzlab.panels.side_by_side.hint','1');localStorage.setItem('mzlab.admin','1');}catch(_){}")
        pg.on("pageerror", lambda e: errs.append(str(e) + " " + str(getattr(e, "stack", ""))[:400]))
        pg.on("console", lambda m: errs.append(m.text) if m.type == "error" and "GL Driver" not in m.text else None)
        pg.goto(URL); pg.wait_for_selector("#drop", timeout=120000)
        pg.wait_for_function("window.QTOOLS", timeout=120000)
        pg.evaluate(PUT, NAMES)
        pg.wait_for_selector('#nav button[data-v="flow"]', timeout=120000); pg.click('#nav button[data-v="flow"]')
        pg.wait_for_function("window.FLOW && FLOW.runners && FLOW.runners.web && document.querySelector('.flx-list') && document.querySelector('.flx-list').__flow", timeout=120000)

        def first():
            r = pg.evaluate(RUN, PLAN); assert not r.get("err"), r["err"]
            assert r["record"], "the run gave no record"
            kept = pg.evaluate(KEPT)
            assert not kept["alone"], "the table of the alignment alone stayed in OPFS"
            for name, nat_name in (("prov.json", "prov.json"), ("report.json", "report.json")):
                nat = native(run / "out" / nat_name); web = json.loads(kept[name])
                assert blank(nat) == blank(web), (name, diff(blank(nat), blank(web)))
            assert kept["report"] == kept["report.json"] and r["record"]["run_report"] == kept["report.json"]
        step("the prov/1 and the run-report/2 of the browser are the records of the native flow run apart from the declared fields", first)

        def again():
            r = pg.evaluate(RUN, PLAN); assert not r.get("err"), r["err"]
            web = json.loads(r["record"]["prov"]); nat = native(run / "out" / "prov.json")
            assert blank(web) == blank(nat), "the record of a run that reuses everything differs"
        step("a second run, which reuses every step, gives the same record", again)

        def failed():
            r = pg.evaluate(FAILED); assert r, "a run with a failed job gave no record"
            web = json.loads(r["prov"]); nat = native(run / "out" / "prov.json")
            assert r["kept"] == r["prov"], "the record of the failed run is not the one kept in OPFS"
            assert web["activity"]["ali"]["error"] == {"error_key": "err.flow.align.polarity", "params": {"positive": PLAN["inputs"][0]["name"], "negative": "b.mzML"}}, web["activity"]["ali"]
            assert "gap" not in web["activity"] and "gap.table" not in web["entity"], "the gap filling that did not run is in the record"
            for i in ("idx", "det"): assert blank(web["activity"][i]) == blank(nat["activity"][i]), (i, diff(blank(nat["activity"][i]), blank(web["activity"][i])))
        step("a run whose alignment failed is recorded with the error and its parameters, without the steps after it", failed)

        def cut_file():
            if CUT is None: print("SKIP cut file: tools/wiff_grande.py needs numpy"); return
            got = pg.evaluate(SOURCE)
            assert CUT.get("warnings") == ["warn.file.truncated"], CUT
            # the page hands `lost` to record_prov, which reads it as its cause among the warnings and itself as the note (run_web_tests.rs)
            assert got.get("lost") == CUT["files"]["c.wiff@1"] and [got["lost"]["cause"]] == CUT["warnings"], (got, CUT)
        step("the facts the browser reads of the index of a cut vendor file give the warning and the counts of the step of flow run", cut_file)
        b.close()
finally:
    srv.terminate(); shutil.rmtree(tmp, ignore_errors=True)
for s in steps: print(s)
print("page errors:", errs)
sys.exit(1 if any(s[1] != "ok" for s in steps) or errs else 0)
