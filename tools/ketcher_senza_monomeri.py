"""Turns off Ketcher's macromolecules mode in the vendored bundle, drops the monomer library nobody uses and removes the eval of its start.

    python3 tools/ketcher_senza_monomeri.py [--dry-run]

Disegno never shows the macromolecules editor (peptides, RNA, DNA: draw.js hides its switch). The bundle still parses and converts its 3.5 MB default
monomer library (JSON.parse + one structure per monomer) every time the editor is created: seconds of main-thread time in the Disegno iframe.
Four changes to assets/index-*.js, all idempotent:
  - the render call gets `disableMacromoleculesEditor:!0` (a prop of Ketcher's Editor component),
  - the default monomer library template literal becomes the empty library `{root:{nodes:[],connections:[],templates:[]}}`,
  - the keyword test of the bundled acorn (paper.js) is built with a Set, not `new Function`: it runs when the module loads, so under a CSP
    without 'unsafe-eval' (the desktop app up to 1.0.0 gave the frame the page CSP) Ketcher never started ("Ketcher did not start"),
  - the window resize listener the store adds at once does nothing while no editor is mounted yet (editor and actionState null): the frame starts at 0 x 0 and gets
    its size while the bundle starts, and Ketcher threw "Cannot read properties of null (reading 'render')".
Run after tools/ketcher_estrai_worker.py; nothing is printed beyond a few short lines (the bundle is a megabyte-long line).
"""
import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "mzlab" / "web" / "vendor" / "ketcher" / "assets"
RENDER = re.compile(r'(\.render\([\w$]+\.jsx\([\w$]+,\{staticResourcesUrl:"\./",structServiceProvider:[\w$]+,)(errorHandler)')
PROP = "disableMacromoleculesEditor:!0,"
# `const G$U = `{ "root": { "nodes": [], "connections": [], "templates": [ ... ] ... }``: the one template literal that starts with this header
LIBRARY = re.compile(r'(var [\w$]+)=`\{\n  "root": \{\n    "nodes": \[\],\n    "connections": \[\],\n    "templates": \[\n      \{\n        "\$ref": "monomerTemplate-[^`]*`')
EMPTY = '`{"root":{"nodes":[],"connections":[],"templates":[]}}`'
# acorn's makePredicate, `function X(a){a=a.split(" ");...;return new Function("str",B)}`: its head is looked for just before the one eval
HEAD = re.compile(r'function ([\w$]+)\(([\w$]+)\)\{\2=\2\.split\(" "\);')
EVAL = re.compile(r'return new Function\("str",[\w$]+\)\}')
NO_EVAL = 'function {f}({a}){{const s=new Set({a}.split(" "));return w=>s.has(w)}}'
# the throttled resize handler, `var B=Q();B.editor.render.update(),F({type:"CLEAR_VISIBLE",...`: `editor` is null until the Editor mounts
RESIZE = re.compile(r'(var ([\w$]+)=[\w$]+\(\);)(\2\.editor\.render\.update\(\),[\w$]+\(\{type:"CLEAR_VISIBLE")')
GUARD = "if(!{v}.editor||!{v}.actionState)return;"
RESIZE_DONE = re.compile(r'var ([\w$]+)=[\w$]+\(\);if\(!\1\.editor\|\|!\1\.actionState\)return;\1\.editor\.render\.update\(\),[\w$]+\(\{type:"CLEAR_VISIBLE"')


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args()
    cands = [p for p in ASSETS.glob("index-*.js") if p.stat().st_size > 1_000_000]
    if len(cands) != 1:
        sys.exit(f"expected one page bundle, found {len(cands)}")
    path = cands[0]
    s = path.read_text("utf8")
    before = len(s)
    if PROP not in s:
        if len(RENDER.findall(s)) != 1:
            print("render call not found; 'staticResourcesUrl:' occurrences:", s.count("staticResourcesUrl:"))
            return 1
        s = RENDER.sub(lambda m: m.group(1) + PROP + m.group(2), s)
    lib = LIBRARY.findall(s)
    if len(lib) == 1:
        s = LIBRARY.sub(lambda m: m.group(1) + "=" + EMPTY, s)
    elif len(lib) > 1:
        print("several monomer libraries found:", len(lib))
        return 1
    elif EMPTY not in s:
        print("monomer library not found")
        return 1
    evals = list(EVAL.finditer(s))
    heads = [h for e in evals[:1] for h in HEAD.finditer(s, max(0, e.start() - 2000), e.start())]
    if len(evals) == 1 and heads:
        h, e = heads[-1], evals[0]
        s = s[:h.start()] + NO_EVAL.format(f=h.group(1), a=h.group(2)) + s[e.end():]
    elif evals:
        print("keyword predicate not found:", len(evals), "evals,", len(heads), "heads")
        return 1
    resize = RESIZE.findall(s)
    if len(resize) == 1:
        s = RESIZE.sub(lambda m: m.group(1) + GUARD.format(v=m.group(2)) + m.group(3), s)
    elif resize or not RESIZE_DONE.search(s):
        print("resize handler not found:", len(resize))
        return 1
    print(f"page bundle {before} -> {len(s)} bytes")
    if not a.dry_run:
        path.write_text(s, "utf8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
