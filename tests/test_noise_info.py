"""The noise region facts shown on the chart (noise-info.js) agree with the engine's estimator: SD (n - 1) about a fitted line, at least 5 scans."""
from pathlib import Path
import subprocess

WEB = Path(__file__).resolve().parents[1] / "mzlab/web"
SETUP = r"""
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
const { describe } = runInNewContext(readFileSync("noise-info.js", "utf8") + "\n({ describe: nzDescribe })", { window: {} });
const ts = n => Array.from({ length: n }, (_, i) => 1 + i * 0.05);
"""


def check(body):
    subprocess.run(["node", "--input-type=module", "-e", SETUP + body], cwd=WEB, check=True)


def test_flat_blank_is_undefined_not_zero_or_infinite():
    check(r"""
const x = ts(20), d = describe(x, x.map(() => 7), [1, 2]);
assert.equal(d.sd, null); assert.equal(d.state, "flat"); assert.ok(d.warn.includes("noise.w.flat"));
""")


def test_too_few_scans_and_non_finite_values():
    check(r"""
const x = ts(20);
assert.equal(describe(x, x.map((_, i) => i % 3), [1, 1.15]).state, "few");
const y = x.map((_, i) => i % 3); y[5] = NaN;
assert.equal(describe(x, y, [1, 2]).state, "nonfinite");
assert.equal(describe(x, y, [1, 2]).sd, null);
""")


def test_known_noise_and_sloping_baseline_give_the_same_sd():
    check(r"""
const x = ts(40), e = x.map((_, i) => (i % 2 ? 1 : -1) * 3);     // +-3 around the line
const flat = describe(x, e.map(v => 100 + v), [1, 3]), slope = describe(x, e.map((v, i) => 100 + 40 * x[i] + v), [1, 3]);
assert.ok(flat.sd > 2.9 && flat.sd < 3.2);
assert.ok(Math.abs(flat.sd - slope.sd) < 0.05, "a drift is not noise");
""")


def test_spike_gaps_negative_residuals_and_irregular_times():
    check(r"""
const x = ts(40), y = x.map((_, i) => (i % 2 ? 1 : -1) * 3 - 5);   // negative values are fine
y[20] = 500;
assert.ok(describe(x, y, [1, 3]).warn.includes("noise.w.spike"));
const xi = x.filter((_, i) => i < 15 || i > 25);                   // a hole of ten scans
assert.ok(describe(xi, xi.map((_, i) => (i % 2 ? 1 : -1) * 3), [1, 3]).warn.includes("noise.w.gaps"));
const clean = describe(x, x.map((_, i) => (i % 2 ? 1 : -1) * 3), [3, 1]);   // reversed ends read the same
assert.equal(clean.lo, 1); assert.equal(clean.warn.length, 0);
""")
