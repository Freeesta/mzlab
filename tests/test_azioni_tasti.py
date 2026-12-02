"""The shortcuts of the registry actions/1 (field `shortcut`): no key twice in the same view, none reserved by the browser, text for Mac and Windows."""
import json
import re
import subprocess
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"
# a key may be on several actions only when their views are disjoint (the key belongs to the view of the chart in focus), or when their `visible` excludes each other
# (chrom.xic on every trace but the PDA one, chrom.wl on the PDA one); Enter on a chromatogram: chrom.avgSel (only with a range) is registered before chrom.specAtRt and wins
DISJOINT = {"x": {"spec.xic", "chrom.xic", "chrom.wl", "uv.wlView", "xic.addIon", "data.xic"}, "enter": {"spec.peak", "chrom.avgSel", "chrom.specAtRt"}}
RESERVED = {("t", True, False), ("n", True, False), ("w", True, False), ("q", True, False), ("l", True, False), ("r", True, False), ("p", True, False), ("s", True, False), ("f", True, False)}


def keys():
    out = []
    for f in sorted(WEB.glob("*.js")):
        for m in re.finditer(r'id: "([\w.]+)"[^\n]*?shortcut: (\{[^}]*\})', f.read_text(encoding="utf8")):
            out.append((m.group(1), dict(re.findall(r'(\w+): ("[^"]*"|true|false)', m.group(2)))))
    src = (WEB / "azioni-tasti.js").read_text(encoding="utf8")
    for k, v, code in re.findall(r'view\("(\w+)", "(\w+)", "(Digit\d)"', src):
        out.append(("app." + k, {"code": f'"{code}"', "alt": "true", "where": '"view"'}))
    for k, key in re.findall(r'passo\("(\w+)", "[\w.]+", "(Arrow\w+)"', src):
        out.append(("app." + k, {"key": f'"{key}"', "alt": "true", "where": '"view"'}))
    return out


def key(s):
    q = lambda k: s.get(k, "").strip('"')
    return ((q("key") or q("code")).lower(), s.get("mod") == "true", s.get("alt") == "true", s.get("shift") == "true")


def test_found_the_wanted_keys():
    ids = {i for i, _ in keys()}
    for want in ("spec.xic", "chrom.specAtRt", "spec.peak", "chrom.intAuto", "spec.measureKey", "view.fullscreen", "app.apri", "app.esporta", "app.dati", "app.disegno", "app.scorciatoie", "app.pannelli", "app.filePrec", "app.fileSucc"):
        assert want in ids, want


def test_no_key_twice_in_the_same_view():
    seen = {}
    for i, s in keys():
        seen.setdefault(key(s), []).append(i)
    for k, ids in seen.items():
        if len(ids) > 1:
            assert set(ids) <= DISJOINT.get(k[0], set()), (k, ids)


def test_no_key_reserved_by_the_browser():
    for i, s in keys():
        assert key(s) not in RESERVED, i
        if s.get("alt") == "true" and "code" in s:
            assert s["code"].strip('"') in ("Digit1", "Digit2", "Digit3"), i
        if s.get("where") == '"chart"':
            assert s.get("mod") != "true" and s.get("alt") != "true", i      # the letters of a chart have no modifiers


def test_text_mac_and_windows():
    js = (f"const fs=require('fs');const A=new Function(fs.readFileSync({str(WEB / 'azioni.js')!r},'utf8')+';return AZIONI;')();"
          "const r=[];for(const p of ['MacIntel','Linux x86_64']){Object.defineProperty(globalThis,'navigator',{value:{platform:p},configurable:true});"
          "r.push([{key:'o',mod:true,where:'view'},{code:'Digit1',alt:true,where:'view'},{key:'x',where:'chart'},{key:'Enter',where:'chart'}].map(s=>A.keyText(s)));}console.log(JSON.stringify(r));")
    mac, win = json.loads(subprocess.run(["node", "-e", js], capture_output=True, text=True, encoding="utf-8", check=True).stdout)
    assert mac == ["⌘O", "⌥1", "X", "Enter"] and win == ["Ctrl+O", "Alt+1", "X", "Enter"]


def test_pressed():
    js = (f"const fs=require('fs');const A=new Function(fs.readFileSync({str(WEB / 'azioni.js')!r},'utf8')+';return AZIONI;')();"
          "const e=(o)=>Object.assign({key:'',code:'',ctrlKey:false,metaKey:false,altKey:false,shiftKey:false},o);"
          "console.log(JSON.stringify([A.pressed({key:'x'},e({key:'x'})),A.pressed({key:'x'},e({key:'X',shiftKey:true})),A.pressed({key:'x'},e({key:'x',ctrlKey:true})),"
          "A.pressed({key:'o',mod:true},e({key:'o',metaKey:true})),A.pressed({code:'Digit1',alt:true},e({code:'Digit1',key:'¡',altKey:true})),A.pressed({key:'?'},e({key:'?',shiftKey:true})),A.pressed({key:'Enter'},e({key:'Enter'}))]));")
    assert json.loads(subprocess.run(["node", "-e", js], capture_output=True, text=True, encoding="utf-8", check=True).stdout) == [True, False, False, True, True, True, True]


def test_every_shortcut_has_a_label_key_of_the_language():
    """The Shortcuts panel writes T(shortcut.label): an action without one made it ask the language for the key `undefined` (data.xic)."""
    lang = "".join(f.read_text(encoding="utf8") for f in sorted((WEB / "lang" / "en").glob("*.js")))
    ids = [(i, s.get("label", "").strip('"')) for i, s in keys() if not i.startswith("app.")]
    assert len(ids) > 10
    for i, label in ids:
        assert label, f"{i}: shortcut without a label"
        assert f'"{label}":' in lang, f"{i}: the label {label} is not a key of lang/en"
