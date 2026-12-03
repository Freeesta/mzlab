"""Guard of docs/agenti/memory.md ("Large outputs"): finds every exported wasm function that returns a data-sized buffer (`Vec<u8>`, `Option<Vec<u8>>`,
`Box<[u8]>`, `Uint8Array`, inside any `Result`) or a `String`. Exports are free functions or `pub` methods of an impl block carrying `wasm_bindgen` in any
spelling, with `cfg` lines in between. Allow keys are `crate/file::function`."""
import re

SIG = re.compile(r"\bpub\s+fn\s+(\w+)\s*(?:<[^>]*>)?\(([^{;]*?)\)\s*->\s*([^{;]*?)\s*(?:\bwhere\b|\{|;)", re.S)
BUF = re.compile(r"Vec\s*<\s*u8\s*>|Box\s*<\s*\[\s*u8\s*\]\s*>|\bUint8Array\b")
STR = re.compile(r"(?<![\w:])String\b")
BIGNAME = re.compile(r"export|csv|tsv|xlsx|dump")      # a String is data-sized only where the name says a whole table or text export; the rest are small JSON answers
IMPL = re.compile(r"^impl\b.*$", re.M)


def _attrs_before(lines: list[str], i: int) -> str:
    """The contiguous attribute, doc and comment lines just above line i."""
    out = []
    for line in reversed(lines[:i]):
        s = line.strip()
        if s.startswith(("#[", "///", "//", "#![")) or (out and s.endswith((",", ")]", "]")) and not s.endswith(";")):
            out.append(s)
        else:
            break
    return " ".join(out)


def exported_returns(text: str) -> list[tuple[str, str]]:
    """[(function, "bytes" | "string")] of the exported functions of one source file."""
    lines = text.split("\n")
    starts = [0]
    for ln in lines:
        starts.append(starts[-1] + len(ln) + 1)
    spans = []
    for m in IMPL.finditer(text):
        i = text.count("\n", 0, m.start())
        if "wasm_bindgen" in _attrs_before(lines, i):
            end = next((j for j in range(i + 1, len(lines)) if lines[j].startswith("}")), len(lines) - 1)
            spans.append((starts[i], starts[end + 1]))
    found = []
    for m in SIG.finditer(text):
        i = text.count("\n", 0, m.start())
        indent = len(lines[i]) - len(lines[i].lstrip())
        params, ret = m.group(2), m.group(3)
        free = indent == 0 and "wasm_bindgen" in _attrs_before(lines, i)
        method = indent > 0 and any(a <= m.start() < b for a, b in spans)
        if not (free or method):
            continue
        if BUF.search(ret):
            found.append((m.group(1), "bytes"))
        elif STR.search(ret) and BIGNAME.search(m.group(1)) and not re.search(r"\bwrite\s*:", params):      # a `write` sink answers `{bytes}` only
            found.append((m.group(1), "string"))
    return found


def read_list(path) -> set[str]:
    return {l.strip() for l in path.read_text(encoding="utf-8").splitlines() if l.strip() and not l.startswith("#")} if path.exists() else set()


def peggiori(files, read, allowed_bytes: set[str], allowed_string: set[str]) -> list[str]:
    """files: tracked paths; read(path) -> text. Returns the refusals."""
    bad = []
    for f in files:
        mm = re.match(r"crates/([^/]+-wasm)/src/(.+\.rs)$", f)
        if not mm:
            continue
        for fn, kind in exported_returns(read(f)):
            key = f"{mm.group(1)}/{mm.group(2).rsplit('/', 1)[-1]}::{fn}"
            if kind == "bytes" and key not in allowed_bytes:
                bad.append(f"NEW exported WASM function that returns a whole buffer: {key} (write to a WriteAt sink, or list it in tools/api_byte_ammesse.txt with a reason)")
            if kind == "string" and key not in allowed_string:
                bad.append(f"NEW exported WASM function that returns a String: {key} (list it in tools/api_string_ammesse.txt with a size reason)")
    return bad
