#!/usr/bin/env python3
"""The reference library: vendor files (any maker, any size) and their msconvert conversions, kept byte for byte as release assets
of the private data repository, so any chat, cloud container or workflow can fetch them without the owner's computer.

    python3 tools/library.py list [--vendor V] [--mode M] [--kind original|conversion] [--json]
    python3 tools/library.py fetch ID|NAME... [--with-conversions] [--json]   # prints the cached paths
    python3 tools/library.py verify [ID...] [--remote]                        # re-hash cached copies; --remote: check the release
    python3 tools/library.py remove ID|ASSET... [--force] [--dry-run]         # delete an incomplete item or a stray asset
    python3 tools/library.py add PATH... --vendor V --instrument I --mode M --source S --license L [--of ID --tool T --command C --variant X] [--dry-run]
    python3 tools/library.py catalog [--write FILE.md]                       # the human catalog, from the release

One item = one run: its files (a .raw; a .wiff with its .wiff.scan; a whole .d folder) or one conversion of it. The item's metadata
(`library-item/1`, with the SHA-256 and size of every original file) is the asset `<id>.json`; its bytes are the assets `<id>.00`,
`<id>.01`, ...: the file itself cut in parts under the 2 GB asset limit, or, for several files, an uncompressed tar of them. Nothing is
ever rewritten: a fetched copy is accepted only when every file has its catalog SHA-256. Data on stdout, progress on stderr; exit 0 ok,
1 a hash mismatch or a failed transfer, 2 usage, 3 not found. A dev tool (standard library + the `gh` command), not part of the program.
"""
import argparse
import datetime
import hashlib
import json
import os
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

REPO = os.environ.get("MZLAB_LIBRARY_REPO", "Freeesta/mzlab-dati")
TAG = os.environ.get("MZLAB_LIBRARY_TAG", "library")
CACHE = Path(os.environ.get("MZLAB_LIBRARY_CACHE") or Path.home() / ".cache" / "mzlab-library")
PART = 1_900_000_000          # under GitHub's 2 GiB per asset, with room for the request
CHUNK = 8 << 20
SCHEMA = "library-item/1"
FIELDS = ("access", "vendor", "instrument", "mode", "polarity", "resolution", "source", "license", "notes")


class Fail(Exception):
    def __init__(self, msg: str, code: int = 1):
        super().__init__(msg)
        self.code = code


def log(msg: str) -> None:
    print(msg, file=sys.stderr, flush=True)


def sha256_of(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while b := f.read(CHUNK):
            h.update(b)
    return h.hexdigest()


def members(paths: list[Path]) -> list[tuple[Path, str]]:
    """Every file of the run with its name inside the item: a folder (.d) keeps its relative tree, a file its own name."""
    out = []
    for p in paths:
        if p.is_dir():
            out += [(f, f.relative_to(p.parent).as_posix()) for f in sorted(p.rglob("*")) if f.is_file()]
        else:
            out.append((p, p.name))
    names = [n for _, n in out]
    if len(set(names)) != len(names):
        raise Fail("two files of the item have the same name", 2)
    return out


def describe(files: list[tuple[Path, str]]) -> list[dict]:
    rows = []
    for p, name in files:
        log(f"hashing {name}")
        rows.append({"path": name, "size": p.stat().st_size, "sha256": sha256_of(p)})
    return rows


def item_id(rows: list[dict]) -> str:
    """The id comes from the bytes: the first 16 hex of the SHA-256 of one file, or of the sorted (path, sha256) list of several."""
    if len(rows) == 1:
        return rows[0]["sha256"][:16]
    text = "\n".join(f"{r['path']}\t{r['sha256']}" for r in sorted(rows, key=lambda r: r["path"]))
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def blob(files: list[tuple[Path, str]], tmp: Path) -> Path:
    """The bytes to upload: the file itself, or a plain tar (no compression, members unchanged) of several."""
    if len(files) == 1:
        return files[0][0]
    out = tmp / "item.tar"
    with tarfile.open(out, "w", format=tarfile.PAX_FORMAT) as t:
        for p, name in files:
            t.add(p, arcname=name, recursive=False)
    return out


def cut(src: Path, iid: str, tmp: Path, part: int = PART) -> list[Path]:
    """`<id>.00`, `<id>.01`, ... : byte ranges of `src`; one part is a link to the source, no copy."""
    size = src.stat().st_size
    if size <= part:
        dst = tmp / f"{iid}.00"
        os.symlink(src.resolve(), dst)
        return [dst]
    parts = []
    with open(src, "rb") as f:
        for i in range((size + part - 1) // part):
            dst = tmp / f"{iid}.{i:02d}"
            left = part
            with open(dst, "wb") as o:
                while left and (b := f.read(min(CHUNK, left))):
                    o.write(b)
                    left -= len(b)
            parts.append(dst)
    return parts


def join(parts: list[Path], dst: Path) -> None:
    with open(dst, "wb") as o:
        for p in parts:
            with open(p, "rb") as f:
                while b := f.read(CHUNK):
                    o.write(b)


def gh_cmd() -> list[str]:
    """`gh`, or a Python script standing in for it (MZLAB_LIBRARY_GH, used by the tests: Windows runs no extensionless script from PATH)."""
    fake = os.environ.get("MZLAB_LIBRARY_GH")
    return [sys.executable, fake] if fake else ["gh"]


def gh(*args: str, stdout=subprocess.PIPE, data: bytes | None = None) -> bytes:
    r = subprocess.run([*gh_cmd(), *args], stdout=stdout, stderr=subprocess.PIPE, input=data)
    if r.returncode:
        raise Fail(f"gh {' '.join(args[:3])}: {r.stderr.decode(errors='replace').strip()[:300]}")
    return r.stdout or b""


def release(create: bool = False) -> dict:
    r = subprocess.run([*gh_cmd(), "api", f"repos/{REPO}/releases/tags/{TAG}"], capture_output=True)
    if r.returncode == 0:
        return json.loads(r.stdout)
    if not create:
        raise Fail(f"no release {TAG} in {REPO} (or no access): {r.stderr.decode(errors='replace').strip()[:200]}", 3)
    body = "Reference library of mzLab: vendor files and their conversions, unchanged. Read with tools/library.py of mzCommons/mzlab."
    return json.loads(gh("api", "-X", "POST", f"repos/{REPO}/releases", "-f", f"tag_name={TAG}", "-f", f"name={TAG}",
                         "-f", f"body={body}", "-F", "prerelease=true"))


def assets() -> dict[str, dict]:
    rel = release()
    out, page = {}, 1
    while True:
        got = json.loads(gh("api", f"repos/{REPO}/releases/{rel['id']}/assets?per_page=100&page={page}"))
        out.update({a["name"]: a for a in got})
        if len(got) < 100:
            return out
        page += 1


def download(asset: dict, dst: Path) -> None:
    tmp = dst.with_name(f"{dst.name}.{os.getpid()}.part")  # two fetches at once each keep their own
    with open(tmp, "wb") as f:
        gh("api", "-H", "Accept: application/octet-stream", f"repos/{REPO}/releases/assets/{asset['id']}", stdout=f)
    if tmp.stat().st_size != asset["size"]:
        raise Fail(f"{asset['name']}: {tmp.stat().st_size} bytes instead of {asset['size']}")
    tmp.rename(dst)


def drop(asset: dict) -> None:
    gh("api", "-X", "DELETE", f"repos/{REPO}/releases/assets/{asset['id']}")


def upload(rel_id: int, path: Path, tries: int = 3) -> None:
    """REST upload (the `gh release` porcelain needs GraphQL, refused in cloud sessions); `--input` streams the file. A transfer cut
    halfway leaves an asset in the `starter` state under the same name: it is deleted before the next try."""
    url = f"https://uploads.github.com/repos/{REPO}/releases/{rel_id}/assets?name={path.name}"
    for i in range(tries):
        try:
            got = json.loads(gh("api", "-X", "POST", url, "-H", "Content-Type: application/octet-stream", "--input", str(path.resolve())))
            if got.get("state") == "uploaded" and got.get("size") == path.stat().st_size:
                return
            log(f"{path.name}: {got.get('state')} {got.get('size')} bytes instead of {path.stat().st_size}")
        except Fail as e:
            log(f"{path.name}: try {i + 1} failed: {e}")
        if (left := assets().get(path.name)) is not None:
            drop(left)
    raise Fail(f"{path.name}: not uploaded after {tries} tries")


def incomplete(item: dict, have: dict[str, dict]) -> list[str]:
    """Parts of an item missing from the release, unfinished (`starter`) or of another size."""
    return [p["asset"] for p in item["parts"] if (a := have.get(p["asset"])) is None or a["state"] != "uploaded" or a["size"] != p["size"]]


def items(have: dict[str, dict] | None = None) -> list[dict]:
    """Every item's metadata, read from its `<id>.json` asset (kept in the cache: an id names fixed bytes)."""
    have = assets() if have is None else have
    meta = CACHE / "meta"
    meta.mkdir(parents=True, exist_ok=True)
    out = []
    for name, a in sorted(have.items()):
        if not name.endswith(".json") or a["state"] != "uploaded":
            continue
        p = meta / name
        if not p.exists() or p.stat().st_size != a["size"]:
            download(a, p)
        out.append(json.loads(p.read_text(encoding="utf-8")))
    return out


def pick(all_items: list[dict], keys: list[str]) -> list[dict]:
    """Items named by id (or its start) or by a file name of theirs."""
    out = []
    for k in keys:
        hit = [i for i in all_items if i["id"].startswith(k) or any(f["path"] == k or Path(f["path"]).name == k for f in i["files"])]
        if not hit:
            raise Fail(f"{k}: not in the library", 3)
        if len({i["id"] for i in hit}) > 1:
            raise Fail(f"{k}: matches {', '.join(i['id'] for i in hit)}; give the id", 2)
        out += [i for i in hit if i not in out]
    return out


def place(item: dict) -> Path:
    return CACHE / "items" / item["id"]


def check(item: dict, full: bool) -> list[str]:
    """Files of a cached item that are missing or differ: by size always, by SHA-256 when `full` or never checked before."""
    root, bad = place(item), []
    ok = root / ".verified"
    full = full or not ok.exists()
    for f in item["files"]:
        p = root / f["path"]
        if not p.is_file() or p.stat().st_size != f["size"] or (full and sha256_of(p) != f["sha256"]):
            bad.append(f["path"])
    if not bad and full:
        ok.write_text(datetime.datetime.now(datetime.timezone.utc).isoformat() + "\n")
    return bad


def fetch(item: dict, have: dict[str, dict]) -> Path:
    root = place(item)
    if root.exists() and not check(item, False):
        return root
    if bad := incomplete(item, have):
        raise Fail(f"{item['id']}: {', '.join(bad)} missing or unfinished in the release; upload the item again with add")
    root.mkdir(parents=True, exist_ok=True)
    (root / ".verified").unlink(missing_ok=True)
    with tempfile.TemporaryDirectory(dir=CACHE) as tmp:
        parts = []
        for p in item["parts"]:
            if p["asset"] not in have:
                raise Fail(f"{item['id']}: asset {p['asset']} missing from the release")
            log(f"downloading {p['asset']} ({p['size'] / 1e6:.0f} MB)")
            parts.append(Path(tmp) / p["asset"])
            download(have[p["asset"]], parts[-1])
            if sha256_of(parts[-1]) != p["sha256"]:
                raise Fail(f"{p['asset']}: SHA-256 differs from the catalog")
        whole = Path(tmp) / "whole"
        join(parts, whole) if len(parts) > 1 else parts[0].rename(whole)
        if item["packing"] == "tar":
            with tarfile.open(whole) as t:
                try:
                    t.extractall(root, filter="data")
                except TypeError:  # Python before 3.11.4 has no filters; the names were written by `add`
                    t.extractall(root)
        else:
            dst = root / item["files"][0]["path"]
            dst.parent.mkdir(parents=True, exist_ok=True)
            whole.rename(dst)
    bad = check(item, True)
    if bad:
        raise Fail(f"{item['id']}: {', '.join(bad)} differ from the catalog after the download")
    return root


def cmd_add(a) -> int:
    paths = [Path(p) for p in a.paths]
    missing = [str(p) for p in paths if not p.exists()]
    if missing:
        raise Fail(f"not found: {', '.join(missing)}", 2)
    files = members(paths)
    rows = describe(files)
    iid = item_id(rows)
    item = {"schema": SCHEMA, "id": iid, "kind": "conversion" if a.of else "original", "files": rows,
            "packing": "tar" if len(rows) > 1 else "none", "added": datetime.date.today().isoformat(),
            **{k: getattr(a, k) for k in FIELDS if getattr(a, k)}}
    if a.of:
        item.update({"of": a.of, "tool": a.tool, "command": a.command, "variant": a.variant})
    with tempfile.TemporaryDirectory() as tmp:
        b = blob(files, Path(tmp))
        item["size"] = b.stat().st_size
        parts = cut(b, iid, Path(tmp), a.part_size)
        same = len(parts) == 1 and len(rows) == 1  # the one part is the file: its hash is known
        item["parts"] = [{"asset": p.name, "size": p.stat().st_size, "sha256": rows[0]["sha256"] if same else sha256_of(p)} for p in parts]
        meta = Path(tmp) / f"{iid}.json"
        meta.write_text(json.dumps(item, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
        if a.dry_run:
            print(json.dumps({"dry_run": True, "item": item}, indent=1))
            return 0
        rel = release(create=True)
        have = assets()  # every page: a release holds hundreds of assets
        for p in [*parts, meta]:
            a = have.get(p.name)
            if a and a["state"] == "uploaded" and a["size"] == p.stat().st_size:
                log(f"{p.name} already in the release: kept")
                continue
            if a:
                log(f"{p.name}: unfinished copy in the release ({a['state']}, {a['size']} bytes): replaced")
                drop(a)
            log(f"uploading {p.name}")
            upload(rel["id"], p)
        if bad := incomplete(item, assets()):
            raise Fail(f"{iid}: {', '.join(bad)} not complete in the release after the upload")
    print(json.dumps({"added": iid, "item": item}, indent=1))
    return 0


def cmd_list(a) -> int:
    sel = [i for i in items() if (not a.vendor or a.vendor.lower() in i.get("vendor", "").lower())
           and (not a.mode or a.mode.lower() in i.get("mode", "").lower()) and (not a.kind or i["kind"] == a.kind)]
    if a.json:
        print(json.dumps([{**i, "cached": place(i).exists() and not check(i, False)} for i in sel], indent=1))
        return 0
    for i in sel:
        name = i["files"][0]["path"] + (f" (+{len(i['files']) - 1})" if len(i["files"]) > 1 else "")
        kind = i.get("variant", "") if i["kind"] == "conversion" else i.get("mode", "")
        print(f"{i['id']}  {i.get('size', 0) / 1e6:9.1f} MB  {i.get('vendor', ''):10} {kind:18} {name}")
    return 0


def cmd_fetch(a) -> int:
    have = assets()
    every = items(have)
    chosen = pick(every, a.keys)
    if a.with_conversions:
        ids = {i["id"] for i in chosen}
        chosen += [i for i in every if i.get("of") in ids and i not in chosen]
    out = []
    for i in chosen:
        root = fetch(i, have)
        out.append({"id": i["id"], "kind": i["kind"], "of": i.get("of"), "variant": i.get("variant"),
                    "dir": str(root), "files": [str(root / f["path"]) for f in i["files"]]})
    if a.json:
        print(json.dumps(out, indent=1))
    else:
        print("\n".join(f for o in out for f in o["files"]))
    return 0


def cmd_verify(a) -> int:
    if a.remote:
        have = assets()
        every = items(have)
        chosen = pick(every, a.keys) if a.keys else every
        bad = {i["id"]: b for i in chosen if (b := incomplete(i, have))}
        known = {p["asset"] for i in every for p in i["parts"]} | {f"{i['id']}.json" for i in every}
        stray = sorted(n for n in have if n not in known)  # parts of an item whose metadata never arrived
        print(json.dumps({"checked": len(chosen), "incomplete": bad, "stray_assets": stray}, indent=1))
        return 1 if bad or stray else 0
    every = items()
    chosen = pick(every, a.keys) if a.keys else [i for i in every if place(i).exists()]
    bad = {i["id"]: b for i in chosen if (b := check(i, True))}
    print(json.dumps({"checked": len(chosen), "bad": bad}, indent=1))
    return 1 if bad else 0


def cmd_remove(a) -> int:
    """Deletes the assets of items (or stray assets by name): only incomplete ones unless --force, never a conversion's original."""
    have = assets()
    every = items(have)
    gone = []
    for k in a.keys:
        if k in have and not k.endswith(".json") and not any(p["asset"] == k for i in every for p in i["parts"]):
            gone.append(k)  # a stray part
            continue
        for i in pick(every, [k]):
            if not a.force and not incomplete(i, have):
                raise Fail(f"{i['id']} is complete: --force to remove it anyway", 2)
            if any(c.get("of") == i["id"] for c in every):
                raise Fail(f"{i['id']} has conversions: remove them first", 2)
            gone += [p["asset"] for p in i["parts"] if p["asset"] in have] + [f"{i['id']}.json"]
    if a.dry_run:
        print(json.dumps({"dry_run": True, "would_remove": gone}, indent=1))
        return 0
    for n in gone:
        drop(have[n])
    print(json.dumps({"removed": gone}, indent=1))
    return 0


def cmd_catalog(a) -> int:
    every = items()
    conv = {}
    for i in every:
        if i["kind"] == "conversion":
            conv.setdefault(i["of"], []).append(i)
    lines = ["# mzLab reference library", "", f"Release `{TAG}` of `{REPO}`; fetch with `python3 tools/library.py fetch ID`.",
             "", "| id | files | MB | vendor | instrument | mode | source | license | conversions |", "|---|---|---|---|---|---|---|---|---|"]
    for i in sorted((i for i in every if i["kind"] == "original"), key=lambda i: (i.get("vendor", ""), i["files"][0]["path"])):
        names = "<br>".join(f["path"] for f in i["files"][:3]) + (f"<br>+{len(i['files']) - 3}" if len(i["files"]) > 3 else "")
        counts = {}
        for c in conv.get(i["id"], []):
            counts[c["variant"]] = counts.get(c["variant"], 0) + 1
        cs = ", ".join(f"{v} ({n})" for v, n in sorted(counts.items()))  # `list --kind conversion` gives their ids
        lines.append(f"| `{i['id']}` | {names} | {i.get('size', 0) / 1e6:.0f} | {i.get('vendor', '')} | {i.get('instrument', '')} | "
                     f"{i.get('mode', '')} | {i.get('source', '')} | {i.get('license', '')} | {cs} |")
    text = "\n".join(lines) + "\n"
    if a.write:
        Path(a.write).write_text(text, encoding="utf-8")
    else:
        print(text, end="")
    return 0


def parser() -> argparse.ArgumentParser:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0], formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("list", help="the items of the library")
    p.add_argument("--vendor"), p.add_argument("--mode"), p.add_argument("--kind", choices=("original", "conversion"))
    p.add_argument("--json", action="store_true")
    p = sub.add_parser("fetch", help="download (or reuse) items, check every SHA-256, print the paths")
    p.add_argument("keys", nargs="+", help="id (or its start) or a file name")
    p.add_argument("--with-conversions", action="store_true", help="also the conversions of the items named")
    p.add_argument("--json", action="store_true")
    p = sub.add_parser("verify", help="re-hash the cached copies; --remote: check the release itself, downloading nothing")
    p.add_argument("keys", nargs="*")
    p.add_argument("--remote", action="store_true", help="parts missing, unfinished or of another size, and stray assets")
    p = sub.add_parser("remove", help="delete an incomplete item or a stray asset from the release (where it can be written)")
    p.add_argument("keys", nargs="+")
    p.add_argument("--force", action="store_true", help="also a complete item")
    p.add_argument("--dry-run", action="store_true")
    p = sub.add_parser("add", help="upload one item (a run, or one conversion of a run) without changing a byte")
    p.add_argument("paths", nargs="+", help="the files of the run: one file, a .wiff and its .wiff.scan, a .d folder")
    for k in FIELDS[1:]:
        p.add_argument(f"--{k}", default="")
    p.add_argument("--access", choices=("public", "private"), required=True,
                   help="public: a deposited dataset that may be named in public text; private: the owner's or a collaborator's file")
    p.add_argument("--of", help="id of the original this item is a conversion of")
    p.add_argument("--tool", default="", help="converter and version (conversion)")
    p.add_argument("--command", default="", help="the exact command line (conversion)")
    p.add_argument("--variant", default="", help="short name of the conversion: profile, vendor-centroid, ...")
    p.add_argument("--part-size", type=int, default=PART)
    p.add_argument("--dry-run", action="store_true", help="hash and describe, upload nothing")
    p = sub.add_parser("catalog", help="the catalog as a Markdown table")
    p.add_argument("--write")
    return ap


def main(argv=None) -> int:
    a = parser().parse_args(argv)
    if a.cmd == "add" and not a.dry_run and not a.of and not (a.vendor and a.source and a.license):
        print("add: an original needs --vendor, --source and --license", file=sys.stderr)
        return 2
    if a.cmd == "add" and a.of and not (a.tool and a.command and a.variant):
        print("add: a conversion needs --tool, --command and --variant", file=sys.stderr)
        return 2
    try:
        return {"list": cmd_list, "fetch": cmd_fetch, "verify": cmd_verify, "add": cmd_add, "catalog": cmd_catalog, "remove": cmd_remove}[a.cmd](a)
    except Fail as e:
        print(f"error: {e}", file=sys.stderr)
        return e.code


if __name__ == "__main__":
    sys.exit(main())
