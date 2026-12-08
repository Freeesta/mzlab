"""Self-update of the REAL app on Linux (AppImage, xvfb, tauri-driver): the app installs a new version of itself from a local latest.json.
Case `good`: the new version (the same AppImage, signed again for version 99.0.0) starts, its engine boots, the watcher keeps it.
Case `broken`: the new version is an ELF that exits at once (signed too): the watcher puts the previous AppImage back and starts it.
Case `forged`: the new version is signed with another key: the install is refused and nothing changes.
The signature is made with the key of the build (TAURI_SIGNING_PRIVATE_KEY and its password), so the app's compiled public key checks it.

    python3 crates/mzlab-desktop/tests/e2e_selfupdate.py --appimage target/desktop/bundle/appimage/mzlab_1.0.0_amd64.AppImage [--case good|broken|forged|all]

Needs Linux, an AppImage built with `createUpdaterArtifacts` and that key, `cargo tauri` (signer), `tauri-driver`, WebKitWebDriver and xvfb-run.
Exit 0 ok, 1 failed, 2 missing tool."""
import argparse
import http.server
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
from measure_old_pc_app import DRIVER_PORT, Driver  # noqa: E402

VERSION = "99.0.0"
READY = "window.MZLAB_LR && window.__TAURI__ && window.__TAURI__.core"
INVOKE = """const done = arguments[arguments.length - 1];
window.__TAURI__.core.invoke(arguments[0], arguments[1]).then(r => done(r), e => done('ERR ' + e));"""
IDENT = "io.github.freeesta.mzlab"


def sign(path: Path, other: bool = False) -> str:
    """The updater signature of `path` bound to VERSION, made with the build key (the signer reads it from the environment) or, `other`,
    with a key made here."""
    env = dict(os.environ)
    if other:
        key = path.parent / "other.key"
        subprocess.run(["cargo", "tauri", "signer", "generate", "--ci", "-p", "x", "-w", str(key)], check=True, stdout=subprocess.DEVNULL)
        env.update(TAURI_SIGNING_PRIVATE_KEY=key.read_text(), TAURI_SIGNING_PRIVATE_KEY_PASSWORD="x")
        key.unlink()
    subprocess.run(["cargo", "tauri", "signer", "sign", "--app-version", VERSION, str(path)], check=True, stdout=subprocess.DEVNULL, env=env)
    return path.with_name(path.name + ".sig").read_text().strip()


def serve(root: Path) -> tuple[http.server.ThreadingHTTPServer, int]:
    handler = lambda *a, **k: http.server.SimpleHTTPRequestHandler(*a, directory=str(root), **k)  # noqa: E731
    http.server.SimpleHTTPRequestHandler.log_message = lambda *a: None
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return srv, srv.server_address[1]


def case(kind: str, appimage: Path, driver: str, timeout: float) -> list[str]:
    with tempfile.TemporaryDirectory(prefix=f"mzlab-selfupdate-{kind}-") as tmp:
        tmp = Path(tmp)
        unit = tmp / "apps" / "mzlab.AppImage"
        unit.parent.mkdir()
        shutil.copy2(appimage, unit)
        original = unit.read_bytes()
        pub = tmp / "pub"
        pub.mkdir()
        payload = pub / "mzlab-new.AppImage"
        shutil.copy2(shutil.which("false") if kind == "broken" else appimage, payload)
        srv, port = serve(pub)
        (pub / "latest.json").write_text(json.dumps({"version": VERSION, "notes": "test", "platforms": {
            "linux-x86_64": {"url": f"http://127.0.0.1:{port}/{payload.name}", "signature": sign(payload, kind == "forged")}}}))
        home = tmp / "home"
        env = dict(os.environ, HOME=str(home), XDG_DATA_HOME=str(home / "data"), XDG_CACHE_HOME=str(home / "cache"), XDG_CONFIG_HOME=str(home / "config"),
                   APPIMAGE_EXTRACT_AND_RUN="1", MZLAB_SELFUPDATE_TEST_ENDPOINT=f"http://127.0.0.1:{port}/latest.json")
        state = home / "data" / IDENT / "selfupdate"
        log = open(tmp / "driver.log", "w+b")
        drv = subprocess.Popen([driver, "--port", str(DRIVER_PORT)], env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        d, fails, t0 = Driver(DRIVER_PORT), [], time.monotonic()
        try:
            time.sleep(1.5)
            d.start([str(unit)])
            d.wait(READY, timeout)
            r = json.loads(d.js_async(INVOKE, "selfupdate_check", {"silent": False}, timeout=60))
            if r.get("status") != "newer" or r.get("version") != VERSION:
                return [f"{kind}: selfupdate_check answered {r}"]
            if kind == "forged":
                r = json.loads(d.js_async(INVOKE, "selfupdate_install", {}, timeout=120))
                print(f"forged: {r}", file=sys.stderr)
                if r.get("status") != "error" or "signature" not in r.get("detail", "").lower():
                    fails.append(f"forged: install answered {r}")
                if unit.read_bytes() != original or (state / "trial.json").exists() or (state / "prev").exists():
                    fails.append("forged: something changed")
                return fails
            try:
                r = d.js_async(INVOKE, "selfupdate_install", {}, timeout=120)
                if r != '{"status":"restarting"}':
                    return [f"{kind}: selfupdate_install answered {r}"]
            except (RuntimeError, OSError):
                pass  # the window may close before the answer arrives
            want = ": kept" if kind == "good" else "restored and started"
            end = time.monotonic() + timeout + 200
            while time.monotonic() < end and want not in _read(state / "watch.log"):
                time.sleep(0.5)
            text = _read(state / "watch.log")
            print(f"{kind}: {time.monotonic() - t0:.1f} s\n{text}", file=sys.stderr)
            if want not in text:
                fails.append(f"{kind}: the watcher did not finish ({want!r} missing)")
            if (state / "trial.json").exists():
                fails.append(f"{kind}: trial.json left behind")
            if kind == "good":
                if unit.read_bytes() != payload.read_bytes() or (state / "prev").exists() or (state / "rolled.json").exists():
                    fails.append("good: the new version was not kept cleanly")
            else:
                rolled = json.loads(_read(state / "rolled.json") or "{}")
                if unit.read_bytes() != original:
                    fails.append("broken: the previous AppImage was not put back")
                if rolled.get("version") != VERSION:
                    fails.append(f"broken: rolled.json {rolled}")
                # the restored version runs and its silent check skips the version that failed
                time.sleep(3)
                if not _running(unit):
                    fails.append("broken: the previous version is not running again")
            return fails
        except (RuntimeError, OSError, TimeoutError) as e:
            return fails + [f"{kind}: {type(e).__name__}: {str(e)[:300]}"]
        finally:
            d.quit()
            os.killpg(drv.pid, signal.SIGKILL)
            drv.wait()
            subprocess.run(["pkill", "-9", "-f", str(tmp)], check=False)
            srv.shutdown()
            if fails:
                log.seek(0)
                sys.stderr.write(log.read()[-3000:].decode(errors="replace"))
            log.close()


def _read(p: Path) -> str:
    try:
        return p.read_text()
    except OSError:
        return ""


def _running(unit: Path) -> bool:
    return subprocess.run(["pgrep", "-f", str(unit)], capture_output=True).returncode == 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--appimage", required=True)
    ap.add_argument("--case", choices=["good", "broken", "forged", "all"], default="all")
    ap.add_argument("--driver", default=shutil.which("tauri-driver") or str(Path.home() / ".cargo/bin/tauri-driver"))
    ap.add_argument("--timeout", type=float, default=180)
    a = ap.parse_args()
    if not sys.platform.startswith("linux"):
        print("e2e_selfupdate.py needs Linux (AppImage, WebKitGTK)", file=sys.stderr)
        return 2
    if not os.environ.get("DISPLAY"):
        os.execvp("xvfb-run", ["xvfb-run", "-a", "-s", "-screen 0 1500x1000x24", sys.executable, __file__, *sys.argv[1:]])
    missing = [p for p in (a.appimage, a.driver) if not os.access(p, os.X_OK)] + ([] if shutil.which("WebKitWebDriver") else ["WebKitWebDriver"])
    missing += [] if os.environ.get("TAURI_SIGNING_PRIVATE_KEY") else ["TAURI_SIGNING_PRIVATE_KEY"]
    if missing:
        print(f"not found or not set: {', '.join(missing)} (see the module docstring)", file=sys.stderr)
        return 2
    fails = []
    for k in (["forged", "good", "broken"] if a.case == "all" else [a.case]):
        fails += case(k, Path(os.path.realpath(a.appimage)), a.driver, a.timeout)
    for f in fails:
        print(f"FAIL: {f}", file=sys.stderr)
    print("app self-update: " + ("FAILED" if fails else "ok"))
    return 1 if fails else 0


if __name__ == "__main__":
    raise SystemExit(main())
