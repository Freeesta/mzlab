"""Search box, help answers (mzlab/web/ricerca-aiuto.js): ten phrasings of a question each find the expected help note of the «?» buttons, and a question about nothing finds none.
The page code runs in node against the real catalog texts (lang/en) and the note list of help.js."""
import json
import re
import shutil
import subprocess
from pathlib import Path

import pytest

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"

RUN = r"""
const vm = require("vm"), fs = require("fs");
const web = process.argv[1], notes = JSON.parse(process.argv[2]), cat = JSON.parse(process.argv[3]), qs = JSON.parse(process.argv[4]);
const HELP = Object.fromEntries(Object.entries(notes).map(([k, c]) => [k, [cat[`help.${c}.title`], cat[`help.${c}.body`]]]));
const ctx = { HELP, I18N: { t: k => cat[k] || k }, window: {}, document: {}, console };
vm.createContext(ctx);
vm.runInContext(fs.readFileSync(web + "/ricerca-aiuto.js", "utf8") + "\nthis.RICHELP = RICHELP;", ctx);
console.log(JSON.stringify(qs.map(q => ctx.RICHELP.find(q, HELP).map(x => x[1]))));
"""


def catalog() -> dict:
    cat = {}
    for p in (WEB / "lang" / "en").glob("*.js"):
        for k, v in re.findall(r'"(help\.\w+\.(?:title|body))":\s*"((?:[^"\\]|\\.)*)"', p.read_text(encoding="utf-8")):
            cat[k] = json.loads(f'"{v}"')
    return cat


@pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")
def test_ten_questions_find_their_help_note():
    notes = dict(re.findall(r'"([\w-]+)":\s*\[I18N\.t\("help\.(\w+)\.title"\)', (WEB / "help.js").read_text(encoding="utf-8")))
    assert len(notes) >= 15, notes
    asks = [
        ("what is signal to noise", "sn"), ("how to read the S/N", "sn"), ("what are neutral losses", "losses"), ("how do I convert to mzML", "convert"),
        ("which contaminants are known", "liste"), ("mouse in the map", "mappa"), ("how to scroll through the scans", "scorrimento"),
        ("why is the file large", "filegrandi"), ("where does this ion come from", "origine"), ("mzML compression", "compressione"),
    ]
    out = subprocess.run(["node", "-e", RUN, str(WEB), json.dumps(notes), json.dumps(catalog()), json.dumps([q for q, _ in asks])], capture_output=True, text=True, check=False)
    assert out.returncode == 0, out.stderr[-1500:]
    got = json.loads(out.stdout)
    for (q, want), ids in zip(asks, got):
        assert want in ids, (q, ids)
    none = subprocess.run(["node", "-e", RUN, str(WEB), json.dumps(notes), json.dumps(catalog()), json.dumps(["zebra giraffe quantum", "how to"])], capture_output=True, text=True, check=False)
    assert json.loads(none.stdout) == [[], []]
