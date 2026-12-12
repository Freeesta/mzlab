"""The page side of quitting with a job running (mzlab/web/quit-jobs.js), run in node with a fake Tauri."""
import json
import subprocess
from pathlib import Path

MJS = Path(__file__).with_name("quit_jobs_node.mjs")


def test_keep_working_does_nothing_and_quit_closes_the_window_after_the_engine_is_told():
    out = json.loads(subprocess.run(["node", str(MJS)], check=True, capture_output=True, encoding="utf-8").stdout)
    assert out["keep"] == [[], ["2 conversions"]], "Keep working: nothing is sent, the window stays"
    assert out["quit"] == [["quit_jobs_ok", "close"], ["2 conversions", "1 flow run"]], "Quit: the engine lets the exit through, then the window closes"
    assert out["once"] == 3, "one question at a time: the second event while the box is open is not asked"


ROOT = Path(__file__).resolve().parent.parent
PROG = ROOT / "mzlab" / "web" / "progresso.js"
BUSY = ROOT / "crates" / "mzlab-desktop" / "src" / "busy.rs"

# Loads progresso.js in node with a fake window (or a fake Tauri one) and records when the leave prompt is armed.
SITE = r"""
const ev = [];
globalThis.window = { addEventListener: (t) => ev.push("+" + t), removeEventListener: (t) => ev.push("-" + t), ...(process.argv[2] === "app" ? { __TAURI__: {} } : {}) };
const { PROGRESSO, LAVORI } = require(process.argv[1]);
const out = { kinds: LAVORI.KINDS, onWindow: window.LAVORI === LAVORI, idle: LAVORI.armed() };
const off = LAVORI.hold("convert"); out.convert = [LAVORI.jobs(), LAVORI.armed()];
off(); off(); out.after = [LAVORI.jobs().total, LAVORI.armed()];
PROGRESSO.begin("a.raw", 10); PROGRESSO.begin("b.raw", 10); out.loading = [LAVORI.jobs().index, LAVORI.armed()];
PROGRESSO.end("a.raw"); out.one = LAVORI.jobs().index; PROGRESSO.end("b.raw"); out.loaded = [LAVORI.jobs().total, LAVORI.armed()];
const f = LAVORI.hold("flow"), g = LAVORI.hold("features"); out.runs = LAVORI.jobs(); f(); g();
try { LAVORI.hold("nap"); out.bad = "taken"; } catch (e) { out.bad = "refused"; }
out.events = ev;
console.log(JSON.stringify(out));
"""


def _site(mode="site"):
    r = subprocess.run(["node", "-e", SITE, str(PROG), mode], check=True, capture_output=True, encoding="utf-8")
    return json.loads(r.stdout)


def test_page_job_kinds_are_the_app_ones():
    fields = [ln.split(":")[0].replace("pub ", "").strip() for ln in BUSY.read_text(encoding="utf-8").split("pub struct Jobs {")[1].split("}")[0].strip().splitlines()]
    assert _site()["kinds"] == fields == ["convert", "index", "flow", "features"]


def test_site_leave_prompt_is_armed_only_while_a_job_runs():
    out = _site()
    assert out["onWindow"] and out["idle"] is False
    assert out["convert"] == [{"convert": 1, "index": 0, "flow": 0, "features": 0, "total": 1}, True]
    assert out["after"] == [0, False], "ended twice counts once"
    assert out["loading"] == [2, True] and out["one"] == 1, "files still loading count as index builds"
    assert out["loaded"] == [0, False]
    assert out["runs"]["flow"] == 1 and out["runs"]["features"] == 1 and out["runs"]["total"] == 2
    assert out["bad"] == "refused"
    assert out["events"] == ["+beforeunload", "-beforeunload"] * 3


def test_app_window_never_arms_the_browser_prompt():
    out = _site("app")
    assert out["convert"][1] is False and out["loading"][1] is False and out["events"] == []
