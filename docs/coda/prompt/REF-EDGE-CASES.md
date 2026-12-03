Read docs/coda/BRIEF.md.

# REF-EDGE-CASES: five edge inputs where the Python reference and Rust disagree

**Goal.** On the five inputs below the reference and the engine give the same answer, and each parity test holds the case so it cannot drift again.

**Why.** Audit C, references against Rust, on origin/main `fef1f149`. About 13,000 edge cases (ties, zeros, n = 0..7, exact window borders) agree; these do not, and no parity test holds them (S4 each):
1. Profile tops on a plateau. `mzlab/peaks.py:34-42` (numpy `convolve`) against `crates/mzlab-core/src/specpeaks.rs:63-84`: two smoothed values that are equal in exact arithmetic differ in the last bit on one side, and `s >= left && s > right` decides a peak. m/z [100.1, 100.2, 100.3, 100.8, 100.9], y [50, 10, 10, 10, 0], `min_rel` 0: Python 1 peak, Rust 2 (an extra one at 100.8). Integer-count profiles of 60 points: 16 of 2000 differ in peak count. The test (`crates/mzlab-core/tests/specpeaks_parity.rs:27`) uses random floats only.
2. `mzlab/statistica.py:203` divides by `lvl + pseudo`: `"pseudo": 0` with a feature absent in the reference raises `ZeroDivisionError` (HTTP 400); `crates/mzlab-core/src/statref.rs:227` answers `"log2fc": null, "absent_in_reference": true`.
3. Pairing with `rt_tol` 0: `tools/valida/abbina.py:20-22` still pairs equal retention times; `crates/mzlab-core/src/pairing.rs:118-128` returns nothing for `ppm <= 0` or `rt_tol <= 0`. Reaches the CLI (`crates/mzlab-cli/src/flow_compare_feats.rs:228`, `rt_tolerance_min`).
4. Rise rule: `tools/localmax_reference.py:92` `d[nxt] > d[valley] / 0.7`; `crates/mzlab-feat/src/untargeted/localmax.rs:13,123` multiplies by `1.0 / 0.7`. y = [1000, 200000, 72154, 103077.14285714287, 1000, 500, 400, 300]: Python 1 peak, Rust 2.
5. Nearly flat traces: `mzlab/ionfamily.py:1099` `cov / sqrt(vx * vy)` gives r = -1.0 or -2.0 when both variances are tiny negatives; `crates/mzlab-core/src/roi_cluster.rs:100-106` gives NaN.

**Read first.** For each case only the lines cited and its generator: `tools/specpeaks_reference.py`, `tools/statistics_reference.py`, `tools/match_reference.py`, `tools/localmax_reference.py`, `tools/roi_cluster_reference.py`. `docs/agenti/test.md` (golden files).

**Done means.**
- Each generator gains its edge case, and the golden is regenerated with the tool, never by hand. Before the fix each case fails: show the five failures on `fef1f149` in the PR body.
- Which side changes: (1) Rust and the reference both decide a tie the same way by rule (for example a relative epsilon on the comparison), stated in a comment; the result no longer depends on the summation order. (2), (5) the reference follows Rust. (3) decide by the CLI contract: either a zero tolerance is refused with an error key on both sides, or exact matches pair on both; no silent empty result. (4) one formula on both sides.
- A change that alters an engine result is listed in the PR body with the old and the new value; parity site = app = CLI stays byte for byte.
- `python3 tools/pre_pr.py` green; guards not raised (wasm caps, `rotte` does not grow).

**Out of scope.** `detect_peaks` on a constant trace and negative intensities in `entropy.rs` (engine notes of the audit PR body); the Kendrick series (row `KMD-SERIES-MULTIPLE`).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
