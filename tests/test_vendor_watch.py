"""tools/vendor_watch.py (SEC-VENDOR-JS-WATCH): the versions of mzlab/web/vendor/README.md are read, a newer release is only a notice, an
advisory on a shipped version is red. The services are replaced by a file (--offline): no network in the tests."""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOOL = ROOT / "tools" / "vendor_watch.py"


def run(tmp_path, answers):
    f = tmp_path / "answers.json"
    f.write_text(json.dumps(answers), encoding="utf-8")
    return subprocess.run([sys.executable, str(TOOL), "--json", "--offline", str(f)], capture_output=True, text=True, timeout=60)


def test_every_package_has_its_version_in_the_readme():
    sys.path.insert(0, str(ROOT / "tools"))
    import vendor_watch as vw
    got = vw.shipped(vw.README.read_text(encoding="utf-8"))
    assert set(got) == set(vw.PACKAGES) and all(v.count(".") == 2 for v in got.values()), got


def test_a_newer_release_is_a_notice_not_a_failure(tmp_path):
    p = run(tmp_path, {"latest": {"ketcher-core": "99.0.0"}, "advisories": {}})
    assert p.returncode == 0, p.stderr
    r = json.loads(p.stdout)
    assert r["schema"] == "vendor-watch/1" and r["advisories"] == 0
    assert next(x for x in r["packages"] if x["package"] == "ketcher-core")["newer"] is True
    assert "::notice::ketcher-core 99.0.0" in p.stderr


def test_an_advisory_on_a_shipped_version_is_red(tmp_path):
    adv = {"openchemlib": [{"ghsa_id": "GHSA-xxxx-yyyy-zzzz", "severity": "high", "summary": "made up for the test"}]}
    p = run(tmp_path, {"latest": {}, "advisories": adv})
    assert p.returncode == 1
    assert json.loads(p.stdout)["advisories"] == 1 and "::error::openchemlib" in p.stderr
