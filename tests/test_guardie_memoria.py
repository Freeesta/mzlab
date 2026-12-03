"""Guards of memory (docs/agenti/memory.md): the peak of the linear memory of the .wasm after each phase, on the synthetic series `piccolo`, must stay under the
recorded value + 10 % (tools/guardie_memoria.json). The growth of WASM memory is deterministic for a given input: it is a guard of the architecture, not a measure of
speed. To record new values on purpose: MZLAB_UPDATE_GUARDS=1 pytest tests/test_guardie_memoria.py (and say why in the PR). Skipped without cargo, the wasm32 target,
wasm-bindgen, node or numpy. The static rules (exported WASM functions that return a whole Vec<u8>, IndexedDB) are in tools/controlla.py and tested here."""
import hashlib
import json
import os
import subprocess
from concurrent.futures import ThreadPoolExecutor
import sys
from pathlib import Path

import pytest
from cargo_util import wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
GUARD = ROOT / "tools" / "guardie_memoria.json"
SLACK = 1.10
BLOCKS_MB = 24  # budget that makes align and proofs of the series `completo` take the way in slabs
sys.path.insert(0, str(ROOT / "tools"))


def run(*a, **kw):
    r = subprocess.run(a, cwd=ROOT, capture_output=True, encoding="utf-8", **kw)
    # the tail of stderr goes into the failure, or a red build in CI shows only the exit status
    assert r.returncode == 0, f"{' '.join(a)} exited {r.returncode}:\n{r.stderr[-4000:]}"
    return r.stdout


needs, test_the_tools_are_there_in_ci = wasm_leg()


def build_wasm(tmp_path):
    for crate, pkg in (("feat", "mzlab-feat-wasm"), ("eng", "mzlab-wasm")):
        run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(tmp_path / crate), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", pkg, runner=run)))


def series(tmp_path, profile):
    ser = tmp_path / f"ser_{profile}"
    run(sys.executable, "tools/feat_mirato.py", "--seed", "2", "--profile", profile, "--scale", "1.0", "--out", str(ser))
    return sorted(str(p) for p in ser.glob("*.mzidx"))


def measure(tmp_path, idx, budget, tag):
    """Peaks of the linear memory after each phase (twice: the growth is deterministic) and the SHA-256 of the two outputs."""
    out = tmp_path / f"out_{tag}"
    out.mkdir()
    env = dict(os.environ, RULES=str(ROOT / "TP_Mine/data/regole_tp_3.json"), BUDGET_MB=str(budget))
    cmd = ("node", "tests/guardie_memoria_node.js", str(tmp_path / "feat"), str(tmp_path / "eng"), str(out), *idx)
    got = json.loads(run(*cmd, env=env))
    assert got == json.loads(run(*cmd, env=env)), "the growth of the memory is not deterministic"
    sha = {n: hashlib.sha256((out / n).read_bytes()).hexdigest() for n in ("series.mzfeat", "series_evid.mzfeat")}
    return got, sha


@needs
def test_peak_memory_of_each_phase_stays_under_the_recorded_value(tmp_path):
    pytest.importorskip("numpy")
    # the build and the two series are independent, and so are the four measures (each has its own output folder): they run at the same time
    with ThreadPoolExecutor(4) as pool:
        built = pool.submit(build_wasm, tmp_path)
        small_job = pool.submit(series, tmp_path, "piccolo")
        big_job = pool.submit(series, tmp_path, "completo")
        built.result()
        small, big = small_job.result(), big_job.result()
        jobs = {
            "byte": pool.submit(measure, tmp_path, small, 192, "piccolo"),
            "completo": pool.submit(measure, tmp_path, big, 192, "completo"),
            "completo_blocchi": pool.submit(measure, tmp_path, big, BLOCKS_MB, "blocchi"),
            "memoria": pool.submit(measure, tmp_path, big, 192, "completo2"),
        }
        done = {k: j.result() for k, j in jobs.items()}
    measured = {k: done[k][0] for k in ("byte", "completo", "completo_blocchi")}
    # the way in slabs (small budget) gives the same bytes as the way in memory
    assert done["completo_blocchi"][1] == done["memoria"][1], "the slabs do not give the bytes of the way in memory"
    if os.environ.get("MZLAB_UPDATE_GUARDS") or os.environ.get("MZLAB_GUARDIE_CREA"):
        GUARD.write_text(json.dumps({"serie": "piccolo e completo (feat_mirato.py --seed 2 --scale 1.0); completo_blocchi = completo con budget di %d MB" % BLOCKS_MB,
                                     "soglia": "valore registrato + 10 %", **measured}, indent=1) + "\n", encoding="utf-8")
    want = json.loads(GUARD.read_text(encoding="utf-8"))
    for name, got in measured.items():
        assert set(got) == set(want[name]), (name, sorted(got), sorted(want[name]))
        over = {k: (got[k], want[name][k]) for k in got if got[k] > want[name][k] * SLACK}
        # what the series is, apart from the paths its index files carry: the SHA-256 of the mzML the generator wrote, the sizes of the indexes, the Python and every phase peak
        # (a failure that only one runner shows is read from these: the generator, or the engine on the same input)
        mzml = hashlib.sha256(b"".join(p.read_bytes() for p in sorted(Path(big[0]).parent.glob("*.mzML")))).hexdigest()[:16]
        sizes = [Path(i).stat().st_size for i in big]
        detail = f"mzML {mzml}, index sizes {sizes}, Python {sys.version.split()[0]}, numpy {sys.modules['numpy'].__version__}, peaks {got}"
        assert not over, f"{name}: peak of the linear memory above the recorded value + 10 %: {over} ({detail})"


def test_a_new_exported_function_that_returns_a_whole_vec_is_refused(monkeypatch, tmp_path):
    import controlla
    assert controlla.static_rules() == []
    monkeypatch.setattr(controlla, "BYTE_API", tmp_path / "vuoto.txt")
    bad = controlla.static_rules()
    assert any("scanbin" in b for b in bad) and any("build_evidence" in b for b in bad), bad


SHAPES = {
    "attr_path_cfg_impl": ('#[cfg(feature = "proofs")]\n#[wasm_bindgen::prelude::wasm_bindgen]\nimpl Ev {\n    pub fn table(&self) -> Vec<u8> {\n        vec![]\n    }\n}\n', "table"),
    "option_vec": ("#[wasm_bindgen]\npub fn decode_job(job: &[u8]) -> Option<Vec<u8>> {\n    None\n}\n", "decode_job"),
    "boxed_slice": ("#[wasm_bindgen]\npub fn whole() -> Box<[u8]> {\n    Box::new([])\n}\n", "whole"),
    "uint8array": ("#[wasm_bindgen]\npub fn push(p: &[u8]) -> Result<Uint8Array, JsValue> {\n    todo!()\n}\n", "push"),
    "string_export": ("#[wasm_bindgen]\npub fn export_table(a: &str) -> Result<String, JsValue> {\n    todo!()\n}\n", "export_table"),
}


@pytest.mark.parametrize("name", sorted(SHAPES))
def test_the_guard_sees_every_shape_of_a_whole_buffer_export(name):
    import guardia_wasm
    src, fn = SHAPES[name]
    bad = guardia_wasm.peggiori(["crates/x-wasm/src/lib.rs"], lambda f: src, set(), set())
    assert any(f"x-wasm/lib.rs::{fn}" in b for b in bad), bad
    ok = guardia_wasm.peggiori(["crates/x-wasm/src/lib.rs"], lambda f: src, {f"x-wasm/lib.rs::{fn}"}, {f"x-wasm/lib.rs::{fn}"})
    assert ok == []


def test_a_write_sink_and_a_private_method_are_not_refused():
    import guardia_wasm
    src = "#[wasm_bindgen]\npub fn table_csv(read: Function, write: Function) -> Result<String, JsValue> {\n    go()\n}\n#[wasm_bindgen]\nimpl A {\n    fn file(&self) -> Uint8Array {\n        todo!()\n    }\n}\n"
    assert guardia_wasm.peggiori(["crates/x-wasm/src/lib.rs"], lambda f: src, set(), set()) == []


def test_allow_keys_carry_the_crate():
    import guardia_wasm
    assert all("/" in k and "::" in k for k in guardia_wasm.read_list(__import__("controlla").BYTE_API) | guardia_wasm.read_list(__import__("controlla").STRING_API))
