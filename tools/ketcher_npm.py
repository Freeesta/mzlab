#!/usr/bin/env python3
"""Writes tools/ketcher-npm.json: the npm packages inside the Ketcher bundle (mzlab/web/vendor/ketcher/), with version, licence and licence texts,
read by tools/third_party_notices.py for THIRD-PARTY-NOTICES.txt. Needs the network (GitHub raw and the npm registry); run it when Ketcher changes.

The list is the production dependency closure of Ketcher's `example` app (the standalone build) in Ketcher's package-lock.json at the tag:
`dependencies`, `optionalDependencies` and non-optional `peerDependencies`, resolved as npm does; Ketcher's own workspaces are Ketcher (Apache-2.0,
`LICENSE.txt` of the vendor folder). Tree shaking may leave some of them out of the bundle: the list errs on the side of naming too many.

    python3 tools/ketcher_npm.py [--tag v3.18.0]
Exit 0 written, 4 network.
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import re
import sys
import tarfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "tools" / "ketcher-npm.json"
ASSETS = ROOT / "mzlab" / "web" / "vendor" / "ketcher" / "assets"
LOCK = "https://raw.githubusercontent.com/epam/ketcher/{tag}/package-lock.json"
LICENSE_FILE = re.compile(r"^[^/]+/(LICEN[CS]E|COPYING|UNLICENSE|NOTICE)[^/]*$", re.I)


def bundle_digest() -> str:
    """SHA-256 over the names and bytes of the bundle's JS files: a new Ketcher makes the list stale."""
    h = hashlib.sha256()
    for f in sorted(ASSETS.glob("*.js")):
        h.update(f.name.encode() + b"\0" + hashlib.sha256(f.read_bytes()).hexdigest().encode() + b"\n")
    return h.hexdigest()


def get(url: str) -> bytes:
    req = urllib.request.Request(url, headers={"User-Agent": "mzlab-notices"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read()


def closure(lock: dict) -> list[tuple[str, dict]]:
    pk = lock["packages"]

    def resolve(frm: str, name: str) -> str | None:
        base = frm
        while True:
            k = (base + "/" if base else "") + "node_modules/" + name
            if k in pk:
                return k
            if not base:
                return None
            base = base.rsplit("/node_modules/", 1)[0] if "/node_modules/" in base else ""

    seen: set[str] = set()
    todo = ["example"]
    while todo:
        k = todo.pop()
        if k in seen:
            continue
        seen.add(k)
        e = pk[k]
        if e.get("link"):
            todo.append(e["resolved"])
            continue
        meta = e.get("peerDependenciesMeta", {})
        deps = [*e.get("dependencies", {}), *e.get("optionalDependencies", {}), *(d for d in e.get("peerDependencies", {}) if not meta.get(d, {}).get("optional"))]
        todo += [r for d in deps if (r := resolve(k, d))]
    return sorted(((k, pk[k]) for k in seen if "node_modules/" in k and not pk[k].get("link")), key=lambda kv: kv[0])


def texts_of(tgz: bytes) -> list[str]:
    out = []
    with tarfile.open(fileobj=io.BytesIO(tgz), mode="r:gz") as t:
        for m in sorted(t.getmembers(), key=lambda m: m.name):
            if m.isfile() and LICENSE_FILE.match(m.name):
                out.append(t.extractfile(m).read().decode("utf-8", errors="replace").replace("\r\n", "\n").strip())
    return out


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--tag", default="v3.18.0")
    a = ap.parse_args(argv)
    try:
        lock = json.loads(get(LOCK.format(tag=a.tag)))
        rows, texts, seen = [], {}, set()
        for path, e in closure(lock):
            name = path.rsplit("node_modules/", 1)[1]
            if (name, e["version"]) in seen:
                continue
            seen.add((name, e["version"]))
            lic = e.get("license") if isinstance(e.get("license"), str) else "see package"
            shas = []
            url = e.get("resolved") or f"https://registry.npmjs.org/{name}/-/{name.rsplit('/', 1)[-1]}-{e['version']}.tgz"
            for t in texts_of(get(url)):
                s = hashlib.sha256(t.encode()).hexdigest()[:16]
                texts[s] = t
                shas.append(s)
            rows.append({"name": name, "version": e["version"], "license": lic, "texts": shas})
            print(f"{name} {e['version']} {lic} {len(shas)}", file=sys.stderr)
    except OSError as err:
        print(f"network: {err}", file=sys.stderr)
        return 4
    doc = {"schema": "ketcher-npm/1", "ketcher": a.tag.lstrip("v"), "bundle_sha256": bundle_digest(),
           "packages": sorted(rows, key=lambda r: (r["name"], r["version"])), "texts": dict(sorted(texts.items()))}
    OUT.write_text(json.dumps(doc, indent=1, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    print(f"{OUT.name}: {len(rows)} packages, {len(texts)} texts, {OUT.stat().st_size} bytes", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
