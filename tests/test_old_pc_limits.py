"""The typical mzlab-cli chain of tools/measure_old_pc.py runs on a small old computer: 2 cores and a 2 GB memory ceiling (RLIMIT_DATA), synthetic
data. It fails only when a step crashes or runs out of memory (non-zero exit, signal); it never looks at a time. Doc: docs/agenti/requirements.md."""
import json
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "tests"))
import cargo_util  # noqa: E402

pytestmark = pytest.mark.skipif(not sys.platform.startswith("linux"), reason="CPU affinity and RLIMIT_DATA are Linux calls; the CI shards run on Linux")


def test_the_cli_chain_runs_on_two_cores_and_2_gb(tmp_path):
    import measure_old_pc   # here, not at the top: it imports `resource`, which Windows lacks, and collection would fail there before the skip
    cargo_util.build("-p", "mzlab-cli")
    lr, hr = measure_old_pc.make_data(tmp_path / "data", "small")
    steps = measure_old_pc.run_chain([str(ROOT / "target/release/mzlab-cli")], lr, hr, tmp_path / "run", cores=2, mem_mb=2048, slow=1)
    bad = [(s["step"], s["code"], s["stderr_tail"]) for s in steps if s["code"] != 0]
    assert not bad, f"a step crashed or ran out of memory under 2 cores / 2048 MB: {bad}"
    assert len(steps) == 3 + len(lr) + 1, [s["step"] for s in steps]
    peaks = json.loads((tmp_path / "run/peaks.json").read_text(encoding="utf-8"))
    assert peaks.get("groups"), "peak table --auto found no peaks of the LR ions"
    csv = (tmp_path / "run/run/exp.csv").read_text(encoding="utf-8")
    assert len(csv.splitlines()) > 1, "the HR Flow run exported no feature row"
