"""Smoke test of the REAL app window on Linux: the built binary under xvfb, driven through tauri-driver and WebKitWebDriver (WebKitGTK, not Chromium).
e2e_shim.py drives the page in Chromium, so an engine that never starts in the webview (WebKitGTK ships the storage features off) went unseen.
Asserts: the page's engine starts (no load failure such as "this browser is too old"), one synthetic LR mzML opens and its TIC is drawn.

    python3 crates/mzlab-desktop/tests/e2e_window.py [--app target/desktop/mzlab] [--driver tauri-driver] [--timeout 180]

Needs Linux, the app built with `--features app`, `tauri-driver`, WebKitWebDriver (package webkit2gtk-driver) and xvfb-run. Exit 0 ok, 1 failed, 2 missing tool."""
import argparse
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from measure_old_pc_app import DRIVER_PORT, OPEN, OPENED, Driver  # noqa: E402

# engine up; a load failure (window.qqFailed, e.g. load.err.oldBrowser) is read on a timeout
READY = "typeof E !== 'undefined' && typeof window.upload === 'function' && window.MZLAB_RUST && document.querySelector('#drop')"
# the chromatogram panel of the opened file holds a drawn trace with a positive top
TIC = "E.panels.some(q => q.type === 'chrom' && q._a && q._a.ymax > 0)"
FAILED_FOR = 10
STATE = "return {failed: window.qqFailed || null, rust: !!window.MZLAB_RUST, storage: !!(navigator.storage && navigator.storage.getDirectory), url: location.href}"


def write_lr(path: Path) -> None:
    import numpy as np
    import dati_sintetici
    dati_sintetici.full_scan(path, 15.0, np.random.default_rng(7))


def run(app: str, driver: str, timeout: float) -> list[str]:
    """The failures, empty when the window passed."""
    with tempfile.TemporaryDirectory(prefix="mzlab-window-") as tmp:
        tmp = Path(tmp)
        lr = tmp / "FullScan-smoke.mzML"
        write_lr(lr)
        home = tmp / "home"
        env = dict(os.environ, HOME=str(home), XDG_DATA_HOME=str(home / "data"), XDG_CACHE_HOME=str(home / "cache"), XDG_CONFIG_HOME=str(home / "config"))
        log = open(tmp / "driver.log", "w+b")
        drv = subprocess.Popen([driver, "--port", str(DRIVER_PORT)], env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        d, fails, t0 = Driver(DRIVER_PORT), [], time.monotonic()
        try:
            time.sleep(1.5)
            d.start([app])
            # a load failure still shown FAILED_FOR seconds later ends the wait (the page may fail once before the reload that turns the storage on)
            try:
                d.wait(f"({READY}) || (window.qqFailed && (window.__smokeFail = window.__smokeFail || Date.now()) < Date.now() - {FAILED_FOR * 1000})", timeout)
            except TimeoutError:
                pass
            if not d.js(f"return !!({READY})"):
                return [f"the engine did not start: {d.js(STATE)}"]
            print(f"engine ready in {time.monotonic() - t0:.1f} s", file=sys.stderr)
            r = d.js_async(OPEN, [str(lr)], timeout=timeout)
            if r != 1:
                return [f"register_paths answered {r!r}"]
            try:
                d.wait(OPENED.format(n=1) + " && " + TIC, timeout)
                print(f"file open and TIC drawn in {time.monotonic() - t0:.1f} s", file=sys.stderr)
            except TimeoutError:
                fails.append(f"the LR file did not open with its TIC in {timeout:.0f} s: {d.js(STATE)}")
            return fails
        except (RuntimeError, OSError) as e:
            return [f"{type(e).__name__}: {str(e)[:300]}"]
        finally:
            d.quit()
            os.killpg(drv.pid, signal.SIGKILL)
            drv.wait()
            if fails or time.monotonic() - t0 > timeout:
                log.seek(0)
                sys.stderr.write(log.read()[-4000:].decode(errors="replace"))
            log.close()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--app", default=str(ROOT / "target/desktop/mzlab"))
    ap.add_argument("--driver", default=shutil.which("tauri-driver") or str(Path.home() / ".cargo/bin/tauri-driver"))
    ap.add_argument("--timeout", type=float, default=180)
    a = ap.parse_args()
    if not sys.platform.startswith("linux"):
        print("e2e_window.py needs Linux (WebKitGTK)", file=sys.stderr)
        return 2
    if not os.environ.get("DISPLAY"):
        os.execvp("xvfb-run", ["xvfb-run", "-a", "-s", "-screen 0 1500x1000x24", sys.executable, __file__, *sys.argv[1:]])
    missing = [p for p in (a.app, a.driver) if not os.access(p, os.X_OK)] + ([] if shutil.which("WebKitWebDriver") else ["WebKitWebDriver"])
    if missing:
        print(f"not found or not executable: {', '.join(missing)} (see the module docstring)", file=sys.stderr)
        return 2
    fails = run(os.path.realpath(a.app), a.driver, a.timeout)
    for f in fails:
        print(f"FAIL: {f}", file=sys.stderr)
    print("app window: " + ("FAILED" if fails else "ok"))
    return 1 if fails else 0


if __name__ == "__main__":
    raise SystemExit(main())
