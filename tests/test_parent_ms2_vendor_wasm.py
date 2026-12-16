"""The engine .wasm (crates/mzlab-wasm, `parent_ms2_native`, what the Flow parent card asks the engine worker for a vendor file) gives the `parentms2/1`
of a synthetic reference MS2 recorded in a vendor file byte for byte like `mzlab-cli mol parent-ms2`: each sample of the two-sample SCIEX `prodotto.wiff`
(tools/wiff_riferimento.py), an Agilent `.D` (tools/agilent_sintetico.py, read through the `agilent` readers module) and a Thermo `.raw` (example `synthetic` of mzlab-lettori) read through the
`thermo` readers module as the site reads it. The app leg is crates/mzlab-desktop/tests/parent_ms2_vendor.rs. A scan or sample the file does not hold is
a keyed error. Skipped without cargo, wasm-bindgen or node on a local machine only; in CI the wasm leg fails instead."""
import json
import subprocess
import sys
from pathlib import Path

import pytest
from cargo_util import build, cli, cli_bin, example_argv, run, wasm_leg, wasm_module

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


def members(p: Path):
    """(logical name, file) as crates/mzlab-cli/src/flow_set.rs names them: a folder leads its names, a .wiff brings its .wiff.scan."""
    if p.is_dir():
        return [(f"{p.name}/{f.relative_to(p).as_posix()}", f) for f in sorted(p.rglob("*")) if f.is_file()]
    scan = p.parent / (p.name + ".scan")
    return [(p.name, p)] + ([(scan.name, scan)] if scan.is_file() else [])


@pytest.fixture(scope="module")
def work(tmp_path_factory):
    d = tmp_path_factory.mktemp("parentms2v")
    build("--target", "wasm32-unknown-unknown", "-p", "mzlab-wasm")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "pkg"), "target/wasm32-unknown-unknown/release/mzlab_wasm.wasm")
    thermo = wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-lettori-wasm", "--no-default-features", "--features", "thermo")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "thermo"), str(thermo))
    # the engine carries no Agilent reader either (core feature `agilent-d` off): a `.D` is opened on the `agilent` module, as the site does
    agilent = wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-lettori-wasm", "--no-default-features", "--features", "agilent")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "agilent"), str(agilent))
    # and no SCIEX `.wiff` reader (core feature `wiff-reader` off): a pair is opened on the `sciex` module
    sciex = wasm_module("--target", "wasm32-unknown-unknown", "-p", "mzlab-lettori-wasm", "--no-default-features", "--features", "sciex")
    run("wasm-bindgen", "--target", "nodejs", "--no-typescript", "--out-dir", str(d / "sciex"), str(sciex))
    build("-p", "mzlab-cli")
    run(sys.executable, str(ROOT / "tools/wiff_riferimento.py"), str(d / "in"))
    run(sys.executable, str(ROOT / "tools/agilent_sintetico.py"), str(d / "in"), "synt.D", "30")
    run(*example_argv("mzlab-lettori", "synthetic", str(d / "syn"), features="tutte"))
    return d


def site(work, ds: Path, scan, sample=None, sha=None):
    plan = work / "plan.json"
    plan.write_text(json.dumps({"pkg": str(work / "pkg"), "thermo": str(work / "thermo"), "agilent": str(work / "agilent"), "sciex": str(work / "sciex"), "file": ds.name, "scan": scan, "sample": sample, "sha": sha,
                                "members": [{"name": n, "path": str(f)} for n, f in members(ds)]}), encoding="utf-8")
    return subprocess.run(["node", str(ROOT / "tests/parent_ms2_vendor_node.js"), str(plan)], cwd=ROOT, capture_output=True, encoding="utf-8")


CASES = [("in/prodotto.wiff", 2, None), ("in/prodotto.wiff", 2, 2), ("in/synt.D", 3, None), ("syn/thermo/synt.raw", 3, None)]


@pytest.mark.parametrize("rel,scan,sample", CASES)
def test_wasm_parent_ms2_of_a_vendor_file_equals_the_cli(work, rel, scan, sample):
    ds = work / rel
    args = ["mol", "parent-ms2", str(ds), "--scan", str(scan), "--json"] + (["--sample", str(sample)] if sample else [])
    want = cli(*args).stdout
    s = site(work, ds, scan, sample)
    assert s.returncode == 0, s.stderr
    assert s.stdout == want
    doc = json.loads(want)
    assert doc["scan"] == scan and doc["source"]["sample"] == (sample or 1)
    assert doc["spectrum"]["peaks"] > 0


def test_the_card_sha_is_the_hashed_member_in_both(work, tmp_path):
    ds = work / "in/prodotto.wiff"
    card = json.loads(cli("mol", "parent", "CCO", "--ms2", str(ds), "--scan", "2", "--json").stdout)
    c = tmp_path / "card.json"
    c.write_text(json.dumps(card), encoding="utf-8")
    want = cli("mol", "parent-ms2", str(ds), "--card", str(c), "--json").stdout
    s = site(work, ds, 2, None, card["ms2"]["sha256"])
    assert s.stdout == want and json.loads(want)["same_file"] is True


def test_the_card_keeps_its_sample_and_parent_ms2_reads_it(work, tmp_path):
    """`mol parent --sample` writes ms2.sample; `mol parent-ms2 --card` reads that sample (= --sample, = the .wasm the Flow card calls with it);
    a --sample given beside the card wins."""
    ds = work / "in/prodotto.wiff"
    card = json.loads(cli("mol", "parent", "CCO", "--ms2", str(ds), "--scan", "2", "--sample", "2", "--json").stdout)
    assert card["ms2"]["sample"] == 2
    c = tmp_path / "card.json"
    c.write_text(json.dumps(card), encoding="utf-8")
    want = cli("mol", "parent-ms2", str(ds), "--card", str(c), "--json").stdout
    assert json.loads(want)["source"]["sample"] == 2
    assert want == cli("mol", "parent-ms2", str(ds), "--scan", "2", "--sample", "2", "--card", str(c), "--json").stdout
    s = site(work, ds, 2, card["ms2"]["sample"], card["ms2"]["sha256"])
    assert s.returncode == 0 and s.stdout == want, s.stderr
    first = cli("mol", "parent-ms2", str(ds), "--card", str(c), "--sample", "1", "--json").stdout
    assert json.loads(first)["source"]["sample"] == 1
    # without --sample the card names none: its bytes are those of a card made before the option
    plain = json.loads(cli("mol", "parent", "CCO", "--ms2", str(ds), "--scan", "2", "--json").stdout)
    assert "sample" not in plain["ms2"]


@pytest.mark.parametrize("scan,sample,key", [(99999, None, "err.parent.scan"), (2, 9, "err.sample.unknown")])
def test_a_missing_scan_or_sample_is_a_keyed_error(work, scan, sample, key):
    r = site(work, work / "in/prodotto.wiff", scan, sample)
    assert r.returncode == 1 and json.loads(r.stderr)["error_key"] == key, r.stderr
    p = subprocess.run(cli_args := [str(cli_bin()), "mol", "parent-ms2", str(work / "in/prodotto.wiff"), "--scan", str(scan)]
                       + (["--sample", str(sample)] if sample else []), cwd=ROOT, capture_output=True, encoding="utf-8")
    assert p.returncode == 5 and key in p.stderr, (cli_args, p.stderr)
