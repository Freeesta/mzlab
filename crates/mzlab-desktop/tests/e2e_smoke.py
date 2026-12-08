"""Start check of the REAL app window on Linux, Windows and macOS: the built binary opens four synthetic LR mzML files given on its command line and, with
MZLAB_SMOKE set, reports whether the page's engine started and the file's TIC was drawn (crates/mzlab-desktop/src/smoke.rs), then quits.
No WebDriver, so it also runs on macOS, where none reaches WKWebView; e2e_window.py drives the Linux window through tauri-driver.

    python3 crates/mzlab-desktop/tests/e2e_smoke.py --app PATH [--timeout 180] [--site DIR]

--site DIR (the gate of pages.yml): the built site is served on 127.0.0.1 and applied by the app as an update before the check (MZLAB_SMOKE_WEB),
so a new site is tried in an existing binary; a binary older than that variable checks only its own page and the run says so (warning, exit 0).

PATH: the binary (Linux target/desktop/mzlab, Windows target/desktop/mzlab.exe) or a macOS .app bundle (its Contents/MacOS binary is used).
Linux without DISPLAY runs itself under xvfb-run. Exit 0 ok, 1 failed, 2 missing app."""
import argparse
import functools
import http.server
import json
import threading
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))


FILES = 4  # synthetic files opened together: the times below are for this set


def write_lr(path: Path, seed: int = 7) -> None:
    import numpy as np
    import dati_sintetici
    dati_sintetici.full_scan(path, 15.0, np.random.default_rng(seed))


def report_times(r: dict, took: float) -> None:
    """One line on stderr and, on CI, a row in the job summary: where the time goes on this system (not a gate)."""
    t = r.get("times")
    if not t:
        return
    ready, op, eng = t["ready_ms"], t["open_ms"], t["engine_ms"]
    print(f"times: page ready {ready:.0f} ms, {FILES} files open {op:.0f} ms, engine busy {eng:.0f} ms of it, {took:.1f} s in all", file=sys.stderr)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as f:
            f.write(f"### App start times ({os.environ.get('RUNNER_OS', sys.platform)}, synthetic data)\n\n"
                    f"| page ready | {FILES} files open | engine busy while they open |\n|---|---|---|\n"
                    f"| {ready / 1000:.2f} s | {op / 1000:.2f} s | {eng / 1000:.2f} s |\n\n")


def binary(app: Path) -> Path:
    if app.suffix == ".app":
        found = sorted((app / "Contents" / "MacOS").glob("*"))
        return found[0] if found else app
    return app


def serve(site: Path) -> tuple[http.server.ThreadingHTTPServer, str]:
    """The site on a free loopback port, quietly."""
    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a):
            pass
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=str(site)))
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv, f"http://127.0.0.1:{srv.server_address[1]}/"


def run(app: Path, timeout: float, site: Path | None = None) -> list[str]:
    """The failures, empty when the window passed."""
    with tempfile.TemporaryDirectory(prefix="mzlab-smoke-") as tmp:
        tmp = Path(tmp)
        lrs = [tmp / f"FullScan-smoke-{i}.mzML" for i in range(FILES)]
        report, home = tmp / "report.json", tmp / "home"
        for i, lr in enumerate(lrs):
            write_lr(lr, 7 + i)
        # an empty profile where the system honours the variables (Linux, macOS); the Windows runner starts empty anyway
        env = dict(os.environ, MZLAB_SMOKE=str(report), MZLAB_SMOKE_TIMEOUT=str(int(timeout)), MZLAB_SMOKE_FILES=str(FILES), HOME=str(home),
                   XDG_DATA_HOME=str(home / "data"), XDG_CACHE_HOME=str(home / "cache"), XDG_CONFIG_HOME=str(home / "config"))
        if sys.platform == "win32":
            env.pop("HOME")
        srv = None
        if site:
            srv, env["MZLAB_SMOKE_WEB"] = serve(site)
        t0 = time.monotonic()
        try:
            p = subprocess.run([str(app), *map(str, lrs)], env=env, capture_output=True, timeout=timeout + 60)
        except subprocess.TimeoutExpired as e:
            out = (e.stderr or b"")[-4000:].decode(errors="replace")
            return [f"the app did not quit within {timeout + 60:.0f} s; stderr tail:\n{out}"]
        finally:
            if srv:
                srv.shutdown()
        took = time.monotonic() - t0
        tail = p.stderr[-4000:].decode(errors="replace")
        if not report.exists():
            return [f"no report (exit code {p.returncode} after {took:.1f} s); stderr tail:\n{tail}"]
        r = json.loads(report.read_text(encoding="utf-8"))
        print(f"report after {took:.1f} s: {json.dumps(r)}", file=sys.stderr)
        report_times(r, took)
        if not r.get("ok") or p.returncode != 0:
            return [f"exit code {p.returncode}, report {json.dumps(r)}; stderr tail:\n{tail}"]
        if site:
            want = json.loads((site / "static" / "manifest.json").read_text(encoding="utf-8"))["version"]
            if "web" not in r:
                print("::warning::this binary predates MZLAB_SMOKE_WEB: only its own page was checked, not the new site", file=sys.stderr)
            elif r["web"] != want:
                return [f"the site was not applied: report web {r['web']!r}, site version {want!r}"]
        return []


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--app", required=True, type=Path)
    ap.add_argument("--timeout", type=float, default=180)
    ap.add_argument("--site", type=Path, help="built site to apply as an update first (pages.yml gate)")
    a = ap.parse_args()
    if sys.platform.startswith("linux") and not os.environ.get("DISPLAY"):
        os.execvp("xvfb-run", ["xvfb-run", "-a", "-s", "-screen 0 1500x1000x24", sys.executable, __file__, *sys.argv[1:]])
    app = binary(a.app.resolve())
    if not app.is_file() or not os.access(app, os.X_OK):
        print(f"not found or not executable: {app}", file=sys.stderr)
        return 2
    site = a.site.resolve() if a.site else None
    if site and not (site / "static" / "manifest.json").is_file():
        print(f"no static/manifest.json in {site}", file=sys.stderr)
        return 2
    fails = run(app, a.timeout, site)
    for f in fails:
        print(f"FAIL: {f}", file=sys.stderr)
    print("app start check: " + ("FAILED" if fails else "ok"))
    return 1 if fails else 0


if __name__ == "__main__":
    raise SystemExit(main())
