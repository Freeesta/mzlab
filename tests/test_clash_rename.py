"""A loose file whose name is already in the list enters under a free name (clashRename, upload-helpers.js), instead of replacing that row."""
import json
import subprocess
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"


def run_node(code: str):
    src = json.dumps(str(WEB / "upload-helpers.js"))
    prog = f"""
    const fs = require('fs');
    global.File = class {{ constructor(parts, name, o) {{ this.name = name; this.type = (o || {{}}).type; }} }};
    global.I18N = {{ t: (k, p) => k + ':' + p.from + '>' + p.to }};
    global.CartCarica = {{ setDir: f => f, dir: () => null }};
    global.ST = {{ files: [{{ name: 'Q.mzML' }}, {{ name: 'q_2.mzML' }}] }};
    const f = (n, extra) => Object.assign(new File([], n, {{}}), extra || {{}});
    eval(fs.readFileSync({src}, 'utf8') + '; global.clashRename = clashRename;');
    {code}
    """
    r = subprocess.run(["node", "-e", prog], capture_output=True, text=True, encoding="utf-8")
    assert r.returncode == 0, r.stderr
    return json.loads(r.stdout.strip().splitlines()[-1])


def test_a_name_in_use_takes_the_next_free_name_and_says_so():
    got = run_node("""
      const rep = { notes: [] };
      const out = clashRename([f('Q.mzML'), f('Z.mzML'), f('Z.mzML'), f('x#1.mzML'), f('A.wiff'), f('B.mzML.gz')], rep);
      console.log(JSON.stringify({ names: out.map(x => x.name), notes: rep.notes }));""")
    assert got["names"] == ["Q_3.mzML", "Z.mzML", "Z_2.mzML", "x#1.mzML", "A.wiff", "B.mzML.gz"]
    assert got["notes"] == ["load.note.nameClash:Q.mzML>Q_3.mzML", "load.note.nameClash:Z.mzML>Z_2.mzML"]


def test_native_files_and_free_names_pass_through_untouched():
    got = run_node("""
      const rep = { notes: [] };
      const a = f('Q.mzML', { mzlabNat: true }), b = f('New.mzML');
      const out = clashRename([a, b], rep);
      console.log(JSON.stringify({ same: out[0] === a && out[1] === b, notes: rep.notes }));""")
    assert got == {"same": True, "notes": []}
