"""Start-up packs of the built site: the classic scripts of the loader's list (`L` of mzlab/web/carica.js) travel in a few JSON files
instead of one request each. The loader runs every script of a pack as its own inline <script>, in the order of the list and one task
each, so a script behaves as when it was a file: its own strict mode, its own errors, the same globals, microtasks done before the next.
A browser runs an inline script only when the page's Content-Security-Policy lists its SHA-256: the hashes go into the CSP <meta> of
the built index.html, next to the names of the packs, and a pack is named after its content. A page therefore gets the packs of its own
build or none, and without them the loader reads the files one by one, as before (the files stay in the site).
Kept as files: the scripts the page ran before the loader, and every script that depends on its own address (it reads
`document.currentScript`, or has a dynamic `import()`, which an inline script resolves against the page and not against `static/`);
the page names them in a second <meta>, so the loader asks for them at once and runs each when its turn in the list comes.
Stdlib only; called by tools/build_site.py after the scripts are shrunk.
"""
from __future__ import annotations

import base64
import hashlib
import json
import re
from pathlib import Path

PACKS = 6                       # files the list is split into: few requests, and still fetched and parsed side by side
META = "mzlab-startup-packs"    # <meta name> of the built page: the ids of its packs, in order, separated by spaces
FILES = "mzlab-startup-files"   # <meta name>: the classic scripts of the list the packs leave as files, to be fetched ahead
PREFIX = "startup-pack-"        # static/startup-pack-<id>.json, id = first 16 hex digits of the SHA-256 of the file
# the scripts index.html and first-paint.js run before the loader (carica.js marks them done): never in a pack
HEAD = ("nomi.js", "avvio-progressivo.js", "features.js", "icons-modi.js", "barra.js")
# the loader runs this text as an inline script before it asks for the packs: where the page may not run it, the packs are not used
PROBE = 'document.currentScript.title="1"'
_LIST = re.compile(r"var L\s*=\s*\[(.*?)\];", re.S)
_OWN_ADDRESS = re.compile(r"document\.currentScript|\bimport\s*\(")
_CSP = re.compile(r'(<meta http-equiv="Content-Security-Policy" content="[^"]*?script-src [^";]*?)( \'wasm-unsafe-eval\'[^"]*">)')


class PackError(ValueError):
    pass


def loader_list(loader: str) -> list[str]:
    """The names of `L` as carica.js writes them (`m:` marks an ES module)."""
    m = _LIST.search(loader)
    if not m:
        raise PackError("carica.js: list L not found")
    return re.findall(r'"([^"]+)"', m.group(1))


def classic(static: Path) -> list[str]:
    """The classic scripts of the list the loader still has to run, in order."""
    return [n for n in loader_list((static / "carica.js").read_text(encoding="utf-8")) if not n.startswith("m:") and n not in HEAD]


def members(static: Path) -> list[str]:
    """The scripts that travel in the packs, in the order of the list: the classic ones the page has not run yet that do not depend on
    their own address. The match is on the text, so a comment or a string that names one of the two only keeps a script as a file."""
    return [n for n in classic(static) if not _OWN_ADDRESS.search((static / n).read_text(encoding="utf-8"))]


def inline_text(static: Path, name: str) -> str:
    """The text the loader runs for `name`: the served script, then its address for the stack traces and the developer tools."""
    return (static / name).read_text(encoding="utf-8") + f"\n//# sourceURL=static/{name}\n"


def csp_hash(text: str) -> str:
    """The CSP source that allows exactly this inline script."""
    return "'sha256-" + base64.b64encode(hashlib.sha256(text.encode("utf-8")).digest()).decode("ascii") + "'"


def split(rows: list[list[str]], n: int = PACKS) -> list[list[list[str]]]:
    """`rows` ([name, text]) in at most `n` runs of about the same size, order kept."""
    if not rows:
        return []
    per = sum(len(t) for _, t in rows) / n
    packs: list[list[list[str]]] = [[]]
    size = 0
    for row in rows:
        if packs[-1] and size + len(row[1]) / 2 > per * len(packs) and len(packs) < n:
            packs.append([])
        packs[-1].append(row)
        size += len(row[1])
    return packs


def pack_site(out: Path) -> tuple[int, int, int]:
    """Writes the packs of the built site `out` and names them, with the hashes of their scripts, in out/index.html.
    Returns (scripts packed, packs, bytes added to index.html)."""
    static = out / "static"
    loader = (static / "carica.js").read_text(encoding="utf-8")
    if PROBE not in loader or f'meta[name="{META}"]' not in loader or f'meta[name="{FILES}"]' not in loader or f'"static/{PREFIX}"' not in loader:
        raise PackError("carica.js does not read the start-up packs as this tool writes them (probe, <meta> names or file prefix)")
    page = out / "index.html"
    html = page.read_text(encoding="utf-8")
    if META in html or list(static.glob(PREFIX + "*.json")):
        raise PackError("the site already has start-up packs")
    packed = members(static)
    rows = [[n, inline_text(static, n)] for n in packed]
    if not rows:
        return 0, 0, 0
    ids = []
    for pack in split(rows):
        data = json.dumps(pack, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
        ids.append(hashlib.sha256(data).hexdigest()[:16])
        (static / f"{PREFIX}{ids[-1]}.json").write_bytes(data)
    if len(set(ids)) != len(ids):
        raise PackError("two start-up packs with the same content")
    hashes = " ".join(dict.fromkeys(csp_hash(t) for t in [PROBE] + [t for _, t in rows]))
    files = " ".join(n for n in classic(static) if n not in packed)
    if not re.fullmatch(r"[\w.-]+\.js( [\w.-]+\.js)*|", files):
        raise PackError(f"a start-up script outside static/ or with an unusual name: {files}")
    metas = f'<meta name="{META}" content="{" ".join(ids)}"><meta name="{FILES}" content="{files}">'
    new, n = _CSP.subn(lambda m: f"{m.group(1)} {hashes}{m.group(2)}{metas}", html)
    if n != 1:
        raise PackError("index.html: one Content-Security-Policy <meta> with script-src ... 'wasm-unsafe-eval' expected")
    page.write_text(new, encoding="utf-8")
    return len(rows), len(ids), len(new.encode("utf-8")) - len(html.encode("utf-8"))
