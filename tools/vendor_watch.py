"""Security watch of the JavaScript shipped in mzlab/web/vendor/ (SEC-VENDOR-JS-WATCH), outside Dependabot because it is built by hand.
Reads the versions written in mzlab/web/vendor/README.md, asks the npm registry for the latest release and the GitHub advisory database for
advisories that affect the shipped version. Exit 0: no advisory (a newer release is only a notice); 1: an advisory affects a shipped
package; 2: a version cannot be read from the README; 3: a service did not answer. Data on stdout (--json for agents), notes on stderr.
Usage: python3 tools/vendor_watch.py [--json] [--offline FILE]   (FILE: {"latest": {pkg: ver}, "advisories": {pkg: [{ghsa_id, summary, severity}]}})"""
import argparse
import json
import os
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
README = ROOT / "mzlab" / "web" / "vendor" / "README.md"
# package of npm -> the pattern of its version in the README
PACKAGES = {
    "ketcher-core": r"Ketcher (\d+\.\d+\.\d+)",
    "ketcher-react": r"Ketcher (\d+\.\d+\.\d+)",
    "ketcher-standalone": r"Ketcher (\d+\.\d+\.\d+)",
    "openchemlib": r"OpenChemLib JS (\d+\.\d+\.\d+)",
}


def shipped(text: str) -> dict[str, str]:
    out = {}
    for pkg, pat in PACKAGES.items():
        m = re.search(pat, text)
        if m:
            out[pkg] = m.group(1)
    return out


def get_json(url: str, token: str = ""):
    req = urllib.request.Request(url, headers={"accept": "application/vnd.github+json" if "github" in url else "application/json", "user-agent": "mzlab-vendor-watch"})
    if token:
        req.add_header("authorization", f"Bearer {token}")
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def online(versions: dict[str, str]) -> tuple[dict, dict]:
    token = os.environ.get("GITHUB_TOKEN", "")
    latest, adv = {}, {}
    for pkg, ver in versions.items():
        latest[pkg] = get_json(f"https://registry.npmjs.org/{pkg}/latest").get("version", "")
        adv[pkg] = get_json(f"https://api.github.com/advisories?ecosystem=npm&affects={pkg}@{ver}&per_page=100", token)
    return latest, adv


def report(versions: dict[str, str], latest: dict, adv: dict) -> dict:
    rows = []
    for pkg, ver in versions.items():
        found = [{"id": a.get("ghsa_id", ""), "severity": a.get("severity", ""), "summary": a.get("summary", "")} for a in adv.get(pkg, [])]
        rows.append({"package": pkg, "shipped": ver, "latest": latest.get(pkg, ""), "newer": bool(latest.get(pkg)) and latest.get(pkg) != ver, "advisories": found})
    return {"schema": "vendor-watch/1", "packages": rows, "advisories": sum(len(r["advisories"]) for r in rows)}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--json", action="store_true", help="the report as JSON (schema vendor-watch/1)")
    ap.add_argument("--offline", help="answers of the services from a file, for tests")
    a = ap.parse_args(argv)
    versions = shipped(README.read_text(encoding="utf-8"))
    if set(versions) != set(PACKAGES):
        print(f"versions not found in {README.relative_to(ROOT)}: {sorted(set(PACKAGES) - set(versions))}", file=sys.stderr)
        return 2
    try:
        if a.offline:
            d = json.loads(Path(a.offline).read_text(encoding="utf-8"))
            latest, adv = d.get("latest", {}), d.get("advisories", {})
        else:
            latest, adv = online(versions)
    except OSError as e:
        print(f"service did not answer: {e}", file=sys.stderr)
        return 3
    r = report(versions, latest, adv)
    if a.json:
        print(json.dumps(r, indent=1))
    for p in r["packages"]:
        if not a.json:
            print(f"{p['package']}: shipped {p['shipped']}, latest {p['latest'] or '?'}, {len(p['advisories'])} advisories")
        if p["newer"]:
            print(f"::notice::{p['package']} {p['latest']} is out (shipped {p['shipped']}): rebuild mzlab/web/vendor/ when convenient", file=sys.stderr)
        for x in p["advisories"]:
            print(f"::error::{p['package']} {p['shipped']}: {x['id']} ({x['severity']}) {x['summary']}", file=sys.stderr)
    return 1 if r["advisories"] else 0


if __name__ == "__main__":
    sys.exit(main())
