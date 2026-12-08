"""The reader of typed text of `mzlab-cli ion read` in the site: the lazy .wasm `textread` (crates/mzlab-textread-wasm, `read`, the call rust-textread.js makes for
`api/read`) answers tests/dati/text_read.json byte for byte, like the app (crates/mzlab-desktop/tests/parity_text_read.rs) and the core
(crates/mzlab-core/tests/text_read.rs), and the CLI prints the same bytes with the exit code of the case (0 read, 2 nothing valid). The wasm leg must fail, not
skip, in CI when its tools are missing (the canary below); a machine without cargo, wasm-bindgen or node skips it."""
import json
import subprocess
from pathlib import Path

import pytest
from cargo_util import build, cli_argv, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()
FIXTURE = ROOT / "tests" / "dati" / "text_read.json"


@pytest.fixture(scope="module")
def pkg(tmp_path_factory):
    d = tmp_path_factory.mktemp("textread")
    build("-p", "mzlab-cli")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), str(wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-textread-wasm")))
    return d / "pkg"


def flags(req):
    out = []
    if req.get("hr"):
        out.append("--hr")
    if req.get("pol"):
        out += ["--pol", "+" if req["pol"] > 0 else "-"]
    if req.get("want"):
        out += ["--want", ",".join(req["want"])]
    return out


def test_the_wasm_answers_the_fixture_and_the_cli_prints_the_same_bytes(pkg):
    cases = json.loads(FIXTURE.read_text(encoding="utf-8"))["cases"]
    assert len(cases) >= 40 and {c["exit"] for c in cases} == {0, 2}
    for c in cases:
        site = run("node", "tests/text_read_wasm_node.js", str(pkg), json.dumps(c["request"], ensure_ascii=False)).stdout
        assert site == c["answer"], c["name"]
        if not c["cli"]:
            continue
        r = subprocess.run(cli_argv("ion", "read", c["request"]["text"], *flags(c["request"]), "--json"), cwd=ROOT, capture_output=True, encoding="utf-8")
        assert r.returncode == c["exit"], c["name"]
        if c["exit"] == 0:
            assert r.stdout == site + "\n", c["name"]
        else:
            # nothing reads: the error/1 envelope of every JSON command, with the read/1 document as its `report`
            env = json.loads(r.stdout)
            assert env["schema"] == "error/1" and env["command"] == "ion read" and env["report"] == json.loads(site), c["name"]
            assert "nothing reads" in env["message"], c["name"]


def test_a_request_without_text_is_a_keyed_error(pkg):
    r = subprocess.run(["node", "tests/text_read_wasm_node.js", str(pkg), '{"hr":true}'], cwd=ROOT, capture_output=True, encoding="utf-8")
    assert r.returncode == 1 and json.loads(r.stderr)["error_key"] == "err.read.input", r.stderr
