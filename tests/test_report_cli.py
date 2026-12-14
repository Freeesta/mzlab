"""`mzlab-cli report` prints the same report text and title as the error box of the site (mzlab/web/bug-report-testo.js, run by node) for the same values:
the CLI's own version, system, mode «cli», engine «native» and no recent errors. Nothing is sent: `sent` is false and the command has no network code."""
import json
import re
import shutil
import subprocess
from pathlib import Path

import pytest
from cargo_util import cli

ROOT = Path(__file__).resolve().parent.parent
pytestmark = pytest.mark.skipif(not shutil.which("node"), reason="node missing")
EN = ROOT / "mzlab" / "web" / "lang" / "en"


def en(key):
    """The English text of a lang key (the site's `t`)."""
    for f in EN.glob("*.js"):
        m = re.search(r'"' + re.escape(key) + r'":\s*"((?:[^"\\]|\\.)*)"', f.read_text(encoding="utf-8"))
        if m:
            return json.loads('"' + m.group(1) + '"')
    raise KeyError(key)


def site(note, version, commit, ua):
    """Body and title the site builds from these values (errore-rapporto.js `testo`, without the page)."""
    t = {k: en(k) for k in ("bug.r.what", "bug.r.diag", "bug.r.none", "errrep.none", "errrep.empty")}
    snap = {"version": version, "commit": commit, "ua": ua, "mode": "cli", "engine": "native", "errors": []}
    src = (f"import * as B from {(ROOT / 'mzlab/web/bug-report-testo.js').as_uri()!r};globalThis.APP_NAME='mzLab';"
           f"const T={json.dumps(t)},t=k=>T[k],what={json.dumps(note)};"
           f"const f=B.campiDiagnostica({json.dumps(snap)},[],s=>s,B.TIPI.crash.keys);"
           "const body=B.rapporto({what:what.trim()||t('errrep.none'),kind:'crash',diag:B.righe(f)},t);"
           "process.stdout.write(JSON.stringify({body,title:B.titolo(what,t('errrep.empty'),B.TIPI.crash.prefix)}))")
    r = subprocess.run(["node", "--input-type=module", "-e", src], capture_output=True, text=True, encoding="utf-8", check=True)
    return json.loads(r.stdout)


@pytest.mark.parametrize("note", ["", "  The map froze  after   zoom\nsecond line", "x " * 60, "Ünïcödé 🧪 " * 9])
def test_the_cli_report_is_the_site_report(note):
    out = cli("report", "--json", "--note", note)
    got = json.loads(out.stdout)
    assert got["schema"] == "report/1" and got["kind"] == "crash" and got["sent"] is False
    m = re.search(r"^- mzLab: (\S+) \((\S+)\)$", got["body"], re.M)
    ua = re.search(r"^- Browser and system: (.+)$", got["body"], re.M).group(1)
    want = site(note, m.group(1), m.group(2), ua)
    assert got["body"] == want["body"] and got["title"] == want["title"]
    assert cli("report", "--note", note).stdout == want["body"] + "\n"


def test_the_command_sends_nothing():
    src = (ROOT / "crates" / "mzlab-cli" / "src" / "cmd" / "report.rs").read_text(encoding="utf-8")
    assert not re.search(r"http|TcpStream|ureq|reqwest", src.split("#[cfg(test)]")[0])
