"""Lab variant of the site (tools/lab/, MZLAB_LAB=1 in tools/build_site.py): the build, the guard script run in node with a fake clock, and the
normal build left alone. The browser side is tests_e2e/e2e_lab.py (CI only)."""
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
BUILD = ROOT / "tools" / "build_site.py"
LAB_JS = ROOT / "tools" / "lab" / "lab.js"
needs_node = pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")


def build(out: Path, lab: str | None):
    env = {k: v for k, v in os.environ.items() if not k.startswith("MZLAB_LAB")}
    if lab:
        env.update(MZLAB_LAB="1", MZLAB_LAB_EXPIRES=lab)
    return subprocess.run([sys.executable, str(BUILD), "--out", str(out)], env=env, capture_output=True, text=True)


@pytest.fixture(scope="module")
def sites(tmp_path_factory):
    d = tmp_path_factory.mktemp("lab")
    assert build(d / "lab", "2026-12-29").returncode == 0
    assert build(d / "normal", None).returncode == 0
    return d / "lab", d / "normal"


def test_normal_build_has_no_trace_of_the_lab(sites):
    _, normal = sites
    assert not (normal / "static" / "lab.js").exists() and not (normal / "robots.txt").exists()
    html = (normal / "index.html").read_text(encoding="utf-8")
    assert "lab.js" not in html and "noindex" not in html and "og:title" in html and not (normal / "theory").exists()


def test_lab_build_head(sites):
    lab, _ = sites
    html = (lab / "index.html").read_text(encoding="utf-8")
    # the guard is the very first script of the page and the page is not indexed or previewed
    assert html.index('<script src="static/lab.js"></script>') < html.index("<script", html.index("</script>"))
    assert '<meta name="robots" content="noindex,nofollow">' in html and "og:" not in html and "canonical" not in html
    # the one policy <meta> comes right behind the guard, before any address of the app: a browser reading ahead while lab.js loads asks for nothing
    guard = '<script src="static/lab.js"></script>'
    assert html.index(guard) + len(guard) == html.index('<meta http-equiv="Content-Security-Policy"') and html.count("Content-Security-Policy") == 1
    assert (lab / "robots.txt").read_text() == "User-agent: *\nDisallow: /\n"
    assert not (lab / "theory").exists()
    js = (lab / "static" / "lab.js").read_text(encoding="utf-8")
    assert 'EXPIRES="2026-12-29"' in js and "__LAB_EXPIRES__" not in js      # as served: tools/js_min.py drops the spaces
    assert "static/lab.js" in json.loads((lab / "static" / "manifest.json").read_text())["files"]


def test_lab_build_ships_no_example_files_but_the_two_example_drawings(sites):
    lab, normal = sites
    names = sorted(p.relative_to(lab).as_posix() for p in lab.rglob("*") if p.is_file())
    assert not (lab / "static" / "esempi").exists()
    assert not [n for n in names if n.startswith("static/esempi/") or n.lower().endswith(".mzml")], names
    drawings = ["static/esempio-frammentazione.png", "static/esempio-trasformazione.png"]      # the two figures of Draw's example link (draw.js)
    assert [n for n in names if n.startswith("static/esempio-")] == drawings, names
    draw = (ROOT / "mzlab" / "web" / "draw.js").read_text(encoding="utf-8")
    assert all(f'"{n.split("/")[1]}"' in draw for n in drawings)      # the very images the link opens
    files = json.loads((lab / "static" / "manifest.json").read_text())["files"]
    assert not [f for f in files if "esempi/" in f or f.lower().endswith(".mzml")]
    assert sorted(f for f in files if "esempio-" in f) == drawings, files
    # the normal build keeps them (and so stays as it was)
    assert (normal / "static" / "esempi" / "FullScan-15min.mzML").is_file() and (normal / "static" / "esempio-trasformazione.png").is_file()


def test_lab_build_hides_the_example_files_but_keeps_the_drawing_link(sites):
    lab, _ = sites
    js = (lab / "static" / "lab.js").read_text(encoding="utf-8")
    assert "#demo" in js and "caricaEsempio" in js
    html = (lab / "index.html").read_text(encoding="utf-8")
    assert 'id="demo"' in html and 'id="ex-link"' in html      # #demo stays in the DOM (shell.js binds it) and lab.js hides it; #ex-link works


@pytest.mark.parametrize("env", [{}, {"MZLAB_LAB_EXPIRES": "2026-13-40"}, {"MZLAB_LAB_EXPIRES": "29/12/2026"}])
def test_lab_build_needs_a_valid_date(tmp_path, env):
    e = {k: v for k, v in os.environ.items() if not k.startswith("MZLAB_LAB")}
    r = subprocess.run([sys.executable, str(BUILD), "--out", str(tmp_path / "x")], env={**e, "MZLAB_LAB": "1", **env}, capture_output=True, text=True)
    assert r.returncode != 0 and "MZLAB_LAB_EXPIRES" in r.stderr


# --- the guard in node: a fake window/document, the clock is injected ---
HARNESS = r"""
const vm = require("vm"), fs = require("fs");
const [file, expires, nowIso, hash, stored] = process.argv.slice(1);
const store = JSON.parse(stored), calls = [];
class Storage { getItem(k) { return k in store ? store[k] : null; } setItem(k, v) { store[k] = String(v); } }
const el = () => ({ style: {}, setAttribute() {}, set textContent(v) { this.text = v; } });
const body = { firstChild: null, insertBefore(e) { this.inserted = e; } };
const head = { appendChild(e) { this.child = e; } };
const doc = { readyState: "complete", body, head, documentElement: { set innerHTML(v) { calls.push(["page", v]); } }, addEventListener() {}, createElement: el };
const win = { stop() { calls.push(["stop"]); }, TOUR: { caricaEsempio: "original" } };
const loc = { hash, pathname: "/qqq/", search: "" };
const RealDate = Date, now = nowIso === "none" ? NaN : RealDate.parse(nowIso);
class FakeDate extends RealDate { static now() { return now; } }
const I18N = { lang: "en", cat: {}, add(l, d) { this.cat[l] = d; }, t(k, p) { return this.cat[this.lang][k].replace("{date}", p.date); } };
const ctx = { window: win, document: doc, location: loc, Storage, Date: FakeDate, history: { replaceState(_, __, u) { loc.hash = u.slice(u.indexOf("#")); } }, addEventListener() {}, setInterval(f) { f(); return 1; }, clearInterval() {}, console };
win.I18N = I18N; Object.assign(win, ctx);
vm.createContext(ctx);
vm.runInContext(fs.readFileSync(file, "utf8").replace("__LAB_EXPIRES__", expires), ctx);
const s = new Storage();
console.log(JSON.stringify({ calls, hash: loc.hash, lab: !!win.MZLAB_LAB, sito: win.SITO_PUBBLICO, admin: ctx.Storage.prototype.getItem.call({ getItem: Storage.prototype.getItem }, "mzlab.admin"),
  adminViaStorage: s.getItem("mzlab.admin"), prefs: s.getItem("mzlab.prefs"), written: (s.setItem("mzlab.admin", "1"), s.getItem("mzlab.admin")),
  banner: body.inserted && body.inserted.text, css: head.child && head.child.text, tour: typeof win.TOUR.caricaEsempio }));
"""


def guard(expires="2026-12-29", now="2026-10-29T12:00:00Z", hash="", stored=None):
    r = subprocess.run(["node", "-e", HARNESS, str(LAB_JS), expires, now, hash, json.dumps(stored or {})], capture_output=True, text=True, check=True)
    return json.loads(r.stdout)


@needs_node
def test_guard_before_the_date_hides_the_admin_mode_and_adds_no_banner():
    r = guard(stored={"mzlab.admin": "1", "mzlab.prefs": "{}"})
    assert r["calls"] == [] and r["lab"] and r["sito"] == {"scaricaApp": False}
    assert r["adminViaStorage"] is None and r["prefs"] == "{}" and r["written"] is None
    assert r.get("banner") is None


def test_flow_is_ungated_in_the_normal_build_and_skipped_in_the_lab():
    """mzFlow has no administrator flag or logo clicks (its dormant switch is ?flow=1, tpmine-loader.js); in the lab build window.MZLAB_LAB keeps it out,
    set by lab.js and read by the loader (the e2e_lab.py run checks the built pages)."""
    web = ROOT / "mzlab" / "web"
    loader, load = (web / "tpmine-loader.js").read_text(encoding="utf-8"), (web / "carica.js").read_text(encoding="utf-8")
    flow = (ROOT / "flow" / "js" / "flow-tool.js").read_text(encoding="utf-8")
    assert "admin" not in loader.lower() and "admin: true" not in flow and "admin" not in load.lower()
    assert "!window.MZLAB_LAB" in loader
    assert "w.MZLAB_LAB = " in LAB_JS.read_text(encoding="utf-8")


@needs_node
def test_guard_hides_the_example_entry_points():
    r = guard()
    assert "#demo" in r["css"] and "display:none" in r["css"]
    assert "ex-link" not in r["css"]      # Draw's example drawings stay reachable
    assert r["tour"] == "function"      # replaced by a no-op: the tour no longer fetches static/esempi


@needs_node
@pytest.mark.parametrize("h,want", [("#/flow", "#/data"), ("#/tpmine", "#/data"), ("#/attributio", "#/data"), ("#/theory", "#/data"), ("#/practice/3", "#/data"), ("#/data", "#/data"), ("#/draw", "#/draw"), ("", "")])
def test_guard_addresses(h, want):
    assert guard(hash=h)["hash"] == want


@needs_node
@pytest.mark.parametrize("now,expired", [("2026-12-29T23:59:59Z", False), ("2026-12-30T00:00:00Z", True), ("2027-06-01T00:00:00Z", True), ("none", True)])
def test_guard_expiry_with_a_fake_clock(now, expired):
    r = guard(now=now)
    assert (r["calls"] != []) == expired
    if expired:
        page = r["calls"][1][1]
        assert r["calls"][0] == ["stop"] and "expired" in page and "scaduta" not in page and not r["lab"] and r.get("banner") is None


@needs_node
@pytest.mark.parametrize("bad", ["", "soon", "2026-13-40", "29/12/2026"])
def test_guard_never_fails_open(bad):
    assert guard(expires=bad)["calls"] != []


def test_qqq_workflow_follows_the_pages_workflow():
    """tools/lab/qqq-pages.yml has the same jobs as .github/workflows/pages.yml (same pinned actions, same build steps); only the triggers, the lab
    variables and the checkout of Freeesta/mzlab main differ."""
    cut = lambda t: t[t.index("# No run is ever cancelled"):]
    main = cut((ROOT / ".github" / "workflows" / "pages.yml").read_text(encoding="utf-8"))
    # the lab copy keeps its single top-level `env:` (lab variables + strict wasm-opt) in the head, so the main one is not part of the comparison
    strict = '# production builds: tools/wasm_opt.sh fails closed here, so no .wasm is tested or published without wasm-opt and its size gate\nenv:\n  MZLAB_WASM_OPT_STRICT: "1"\n\n'
    assert strict in main
    main = main.replace(strict, "")
    qqq = cut((ROOT / "tools" / "lab" / "qqq-pages.yml").read_text(encoding="utf-8"))
    co = "          repository: Freeesta/mzlab\n          ref: main\n"
    assert co in qqq and qqq.replace("        with:\n" + co, "") == main
    head = (ROOT / "tools" / "lab" / "qqq-pages.yml").read_text(encoding="utf-8").split("# No run is ever cancelled")[0]
    assert "schedule:" in head and "workflow_dispatch:" in head and 'MZLAB_LAB: "1"' in head and 'MZLAB_LAB_EXPIRES: "2026-12-29"' in head
    assert "secrets." not in qqq and "PAT" not in qqq
    assert (ROOT / "tools" / "lab" / "README.md").stat().st_size <= 2048


def _strict_load(path):
    """YAML loader that rejects a duplicate key at any mapping level (GitHub Actions rejects it; a lenient parser would keep the last one)."""
    import yaml

    class Strict(yaml.SafeLoader):
        pass

    def mapping(loader, node, deep=False):
        keys = [loader.construct_object(k, deep=True) for k, _ in node.value]
        dup = sorted({str(k) for k in keys if keys.count(k) > 1})
        assert not dup, f"duplicate key(s) {dup} at line {node.start_mark.line + 1}"
        return yaml.SafeLoader.construct_mapping(loader, node, deep)

    Strict.add_constructor(yaml.resolver.BaseResolver.DEFAULT_MAPPING_TAG, mapping)
    return yaml.load(path.read_text(encoding="utf-8"), Strict)


def test_qqq_workflow_is_strictly_valid_and_keeps_the_lab_variables():
    """A duplicate top-level `env:` once risked dropping MZLAB_LAB and publishing the FULL edition as the lab site."""
    wf = _strict_load(ROOT / "tools" / "lab" / "qqq-pages.yml")
    env = wf["env"]
    assert env["MZLAB_LAB"] == "1" and env["MZLAB_LAB_EXPIRES"] and env["MZLAB_WASM_OPT_STRICT"] == "1"
    assert wf["permissions"] == {"contents": "read"}
    trig = wf.get("on", wf.get(True))  # PyYAML reads the bare key `on` as True
    assert set(trig) == {"schedule", "workflow_dispatch"}
    perms = wf["jobs"]["deploy"]["permissions"]
    assert perms["pages"] == "write" and perms["id-token"] == "write"
    # the jobs without a consumer in the lab repository are skipped there, and deploy does not wait for them
    assert wf["jobs"]["native-e2e"]["if"] == "github.repository == 'Freeesta/mzlab'"
    assert set(wf["jobs"]["deploy"]["needs"]) == {"assemble", "smoke", "app-gate"}
    assert wf["jobs"]["app-gate"]["if"].endswith("github.repository == 'Freeesta/mzlab'")
    assert "native-e2e" not in wf["jobs"]["assemble"]["needs"]


def test_main_workflows_have_no_duplicate_keys():
    for p in sorted((ROOT / ".github" / "workflows").glob("*.yml")):
        _strict_load(p)
