"""complete_index of the libraries .wasm gives the same bytes as the native engine and as a full build (crates/mzlab-lib, examples `build` and `complete`), through Node.
Skipped without cargo, the wasm32 target, wasm-bindgen or node. The library is synthetic."""
import json
import random
import subprocess
from pathlib import Path

from cargo_util import build, example_argv, wasm_leg

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


def msp(n):
    rnd = random.Random(7)
    out = []
    for i in range(n):
        prec = 150 + rnd.random() * 600
        peaks = sorted({round(40 + rnd.random() * (prec - 60), 3) for _ in range(18)})
        out.append(f"Name: Synthetic {i}\nPrecursorMZ: {prec:.4f}\nIonMode: {'Positive' if i % 4 else 'Negative'}\nInChIKey: {i:014X}-AAAAAAAAAA-N\n"
                   f"Num Peaks: {len(peaks)}\n" + "\n".join(f"{m} {10 + rnd.random() * 990:.1f}" for m in peaks) + "\n")
    return "\n".join(out)


def test_wasm_native_and_a_full_build_give_the_same_completed_bytes(tmp_path):
    def run(*a, **k):
        return subprocess.run(a, cwd=ROOT, check=True, capture_output=True, encoding="utf-8", **k)
    (tmp_path / "lib.msp").write_text(msp(1500), encoding="utf-8")
    src, slim, full = (str(tmp_path / x) for x in ("lib.msp", "slim.mzlib", "full.mzlib"))
    run(*example_argv("mzlab-lib", "build", src, full))
    run(*example_argv("mzlab-lib", "build", src, slim, "--slim"))
    native = tmp_path / "native.mzlib"
    native.write_bytes(Path(slim).read_bytes())
    run(*example_argv("mzlab-lib", "complete", str(native)))
    assert native.read_bytes() == Path(full).read_bytes() and Path(slim).stat().st_size * 2 < Path(full).stat().st_size
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-lib-wasm")
    pkg = tmp_path / "pkg"
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(pkg), "target/wasm32-unknown-unknown/release/mzlab_lib_wasm.wasm")
    got = json.loads(run("node", str(ROOT / "tests" / "slim_wasm_node.js"), str(pkg), slim, str(tmp_path / "wasm.mzlib")).stdout)
    assert got["added"] is True and got["again"] is False and got["bytes"] == Path(full).stat().st_size
    assert (tmp_path / "wasm.mzlib").read_bytes() == Path(full).read_bytes()
