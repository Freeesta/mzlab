"""Compare followed WASM peaks with an independent native integration.
Check the noise reference separately so a correct area cannot mask a spurious S/N.
"""
# covers: mzlab/web/rust-bridge-info.js, crates/mzlab-core/src/manint_follow.rs, crates/mzlab-core/src/manint_fig.rs, crates/mzlab-core/src/peakq_lr.rs
import csv
import json
import math
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from cli_cmd import cli_command
from lib import Run, free_port, sync_playwright


def table(page, files, windows):
    return page.evaluate("""async body => {
        const response = await fetch("api/mantraces", {method:"POST",
            headers:{"content-type":"application/json"}, body:JSON.stringify(body)});
        if (!response.ok) throw Error(await response.text());
        return response.text();
    }""", {"files": json.dumps(files), "windows": json.dumps(windows), "sums": False})


def trace(name, apex, height, rate):
    # Gaussian peak with sigma 3.2 s, on a small periodic background.
    rt = [i / rate for i in range(6 * rate)]
    y = [round(50 + i % 5 + height * math.exp(-0.5 * ((t - apex) * 60 / 3.2) ** 2), 1)
         for i, t in enumerate(rt)]
    return {"name": name + ".mzML", "transitions": [{"q1": 180.1, "rt": rt, "y": y}]}


def check_follow(page, folder):
    source = trace("source", 3, 80000, 75)
    target = trace("target", 3.3, 60000, 100)
    blank = trace("blank", 0, 0, 75)
    bounds = folder / "windows.json"
    traces = folder / "traces.json"
    traces.write_text(json.dumps([target]))
    bounds.write_text(json.dumps([dict(file=0, tr=0, a=3.1, b=3.5, baseline="zero")]))
    result = subprocess.check_output(cli_command() + [
        "peak", "table", "--traces", str(traces), "--windows", str(bounds)], text=True)
    reference, = csv.DictReader(result.splitlines())
    assert reference["origin"] == "manual" and float(reference["area"]) > 0, reference
    for files in ([source, target, blank], [blank, target, source], [target, source], [source, blank]):
        windows = [dict(file=files.index(source), tr=0, a=2.8, b=3.2, baseline="zero", follow=True)]
        rows = list(csv.DictReader(table(page, files, windows).splitlines()))
        assert [r["file"] for r in rows] == [f["name"] for f in files], rows
        by_name = {r["sample"]: r for r in rows}
        assert by_name["source"]["origin"] == "manual", rows
        if blank in files:
            assert by_name["blank"]["origin"] == "no_peak", rows
        if target not in files:
            continue
        row = by_name["target"]
        assert row["origin"] == "shifted" and float(row["shift_min"]) == 0.3, row
        for key in ("start_min", "end_min", "apex_rt_min", "area", "height", "snr", "baseline"):
            assert row[key] == reference[key], (key, row, reference)
        assert row["area"] != by_name["source"]["area"], rows


def check_noise(page, folder):
    counts = [0.1] * 7 + [11, 9, 10, 9, 11, 0, 50, 100, 50, 0]
    files = [{"name": "peak.mzML", "transitions": [{"q1": 100.1, "rt": list(range(17)), "y": counts}]}]
    traces = folder / "traces.json"
    traces.write_text(json.dumps(files))
    bounds = folder / "windows.json"
    # The second reference has mean 10 and sample SD 1. The peak height is 100.
    for noise, expected in [([0, 6], ""), ([7, 11], "100.0"), ([7, 10], "")]:
        window = dict(file=0, tr=0, a=12, b=16, baseline="zero", noise=noise)
        windows = {"columns": ["sn"], "windows": [window]}
        bounds.write_text(json.dumps(windows))
        native = subprocess.check_output(cli_command() + [
            "peak", "table", "--traces", str(traces), "--windows", str(bounds)])
        wasm = table(page, files, windows)
        assert wasm.encode() == native, (noise, wasm, native)
        row, = csv.DictReader(wasm.splitlines())
        assert row["sn_zone"] == expected, row
        assert float(row["area"]) == 12000 and float(row["height"]) == 100, row


with TemporaryDirectory() as tmp:
    server = Run(port=free_port(), wd=str(Path(tmp) / "wd"))
    try:
        with sync_playwright() as pw:
            page = server.page(pw)
            check_follow(page, Path(tmp))
            check_noise(page, Path(tmp))
    finally:
        server.close()
