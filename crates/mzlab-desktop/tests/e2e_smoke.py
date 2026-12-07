"""Start check of the REAL app window on Linux, Windows and macOS: the built binary opens one synthetic LR mzML given on its command line and, with
MZLAB_SMOKE set, reports whether the page's engine started and the file's TIC was drawn (crates/mzlab-desktop/src/smoke.rs), then quits.
No WebDriver, so it also runs on macOS, where none reaches WKWebView; e2e_window.py drives the Linux window through tauri-driver.

    python3 crates/mzlab-desktop/tests/e2e_smoke.py --app PATH [--timeout 180]

PATH: the binary (Linux target/desktop/mzlab, Windows target/desktop/mzlab.exe) or a macOS .app bundle (its Contents/MacOS binary is used).
Linux without DISPLAY runs itself under xvfb-run. Exit 0 ok, 1 failed, 2 missing app."""
import argparse
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))


def write_lr(path: Path) -> None:
    import numpy as np
    import dati_sintetici
    dati_sintetici.full_scan(path, 15.0, np.random.default_rng(7))


def binary(app: Path) -> Path:
    if app.suffix == ".app":
        found = sorted((app / "Contents" / "MacOS").glob("*"))
        return found[0] if found else app
    return app


def run(app: Path, timeout: float) -> list[str]:
    """The failures, empty when the window passed."""
    with tempfile.TemporaryDirectory(prefix="mzlab-smoke-") as tmp:
        tmp = Path(tmp)
        lr, report, home = tmp / "FullScan-smoke.mzML", tmp / "report.json", tmp / "home"
        write_lr(lr)
        # an empty profile where the system honours the variables (Linux, macOS); the Windows runner starts empty anyway
        env = dict(os.environ, MZLAB_SMOKE=str(report), MZLAB_SMOKE_TIMEOUT=str(int(timeout)), HOME=str(home),
                   XDG_DATA_HOME=str(home / "data"), XDG_CACHE_HOME=str(home / "cache"), XDG_CONFIG_HOME=str(home / "config"))
        if sys.platform == "win32":
            env.pop("HOME")
        t0 = time.monotonic()
        try:
            p = subprocess.run([str(app), str(lr)], env=env, capture_output=True, timeout=timeout + 60)
        except subprocess.TimeoutExpired as e:
            out = (e.stderr or b"")[-4000:].decode(errors="replace")
            return [f"the app did not quit within {timeout + 60:.0f} s; stderr tail:\n{out}"]
        took = time.monotonic() - t0
        tail = p.stderr[-4000:].decode(errors="replace")
        if not report.exists():
            return [f"no report (exit code {p.returncode} after {took:.1f} s); stderr tail:\n{tail}"]
        r = json.loads(report.read_text(encoding="utf-8"))
        print(f"report after {took:.1f} s: {json.dumps(r)}", file=sys.stderr)
        if not r.get("ok") or p.returncode != 0:
            return [f"exit code {p.returncode}, report {json.dumps(r)}; stderr tail:\n{tail}"]
        return []


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--app", required=True, type=Path)
    ap.add_argument("--timeout", type=float, default=180)
    a = ap.parse_args()
    if sys.platform.startswith("linux") and not os.environ.get("DISPLAY"):
        os.execvp("xvfb-run", ["xvfb-run", "-a", "-s", "-screen 0 1500x1000x24", sys.executable, __file__, *sys.argv[1:]])
    app = binary(a.app.resolve())
    if not app.is_file() or not os.access(app, os.X_OK):
        print(f"not found or not executable: {app}", file=sys.stderr)
        return 2
    fails = run(app, a.timeout)
    for f in fails:
        print(f"FAIL: {f}", file=sys.stderr)
    print("app start check: " + ("FAILED" if fails else "ok"))
    return 1 if fails else 0


if __name__ == "__main__":
    raise SystemExit(main())
