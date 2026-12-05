"""«Open selected» after the copy ahead of the «Choose samples» dialog (mzlab/web/rust-prefetch.js `ready`, rust-nativo.js `putHeld`), run by node with a fake OPFS: no copy re-check per member at Open, the same stub bytes, and failures mid-copy, Open in the copy phase, untick, X, reopening after X, two dialogs at once and the sweep fall back to the check. Node is required: the test fails, it never skips."""
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def test_open_after_the_copy_ahead_checks_nothing_again():
    r = subprocess.run(["node", str(ROOT / "tests" / "open_ready_node.mjs"), str(ROOT / "mzlab" / "web")], capture_output=True, text=True, check=False)
    assert r.returncode == 0, (r.stdout + r.stderr)[-3000:]
    assert r.stdout.strip() == "ok"
