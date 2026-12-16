"""feat-manifesto.js: a manifest that cannot be fetched (network or server error) is asked again; a missing one (404) is answered once as empty."""
import shutil
import subprocess
from pathlib import Path

import pytest

JS = Path(__file__).resolve().parent.parent / "mzlab" / "web" / "feat-manifesto.js"
pytestmark = pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")

SCRIPT = f"""
import {{ featManifest }} from {JS.as_uri()!r};
const answers = [() => Promise.reject(new TypeError("offline")), () => ({{ ok: false, status: 503 }}), () => ({{ ok: true, json: async () => ({{ a: 1 }}) }})];
let calls = 0;
globalThis.fetch = async () => answers[calls++]();
const base = "http://x/wasm-feat/";
const out = [await featManifest(base), await featManifest(base), await featManifest(base), await featManifest(base)];
console.log(JSON.stringify({{ out, calls }}));
"""

SCRIPT_404 = f"""
import {{ featManifest }} from {JS.as_uri()!r};
let calls = 0;
globalThis.fetch = async () => {{ calls++; return {{ ok: false, status: 404 }}; }};
const base = "http://x/wasm-feat/";
console.log(JSON.stringify({{ out: [await featManifest(base), await featManifest(base)], calls }}));
"""


def run(script):
    r = subprocess.run(["node", "--input-type=module", "-e", script], capture_output=True, text=True, timeout=60)
    assert r.returncode == 0, r.stderr
    return r.stdout.strip().splitlines()[0]


def test_a_failed_fetch_is_retried_and_a_good_one_is_kept():
    # offline, 503, then the real manifest: the fourth request reuses it
    assert run(SCRIPT) == '{"out":[{},{},{"a":1},{"a":1}],"calls":3}'


def test_a_missing_manifest_is_asked_only_once():
    assert run(SCRIPT_404) == '{"out":[{},{}],"calls":1}'
