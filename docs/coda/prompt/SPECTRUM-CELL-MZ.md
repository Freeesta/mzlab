Read docs/coda/BRIEF.md.

# SPECTRUM-CELL-MZ: A spectrum cell with no positive intensity keeps its m/z

**Goal.** The spectrum route gives each cell a real m/z when the summed intensity of the cell is zero or negative, instead of dividing by a clamp.

**Why.** A point with intensity 0 comes back at m/z 0, one with a negative intensity at about 1e27: a wrong m/z in the answer of `spectrum get`, the page and the app, at exit 0.

**Read first.** `crates/mzlab-core/src/spectrum.rs` (the cell loop around `:140-170`); `crates/mzlab-desktop/tests/parity_routes.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. Engine code, found while auditing the index; if AUDIT-A wrote a row for the same lines, one of the two is dropped.
- `crates/mzlab-core/src/spectrum.rs:154` and `:165`: `cm.push(smy / sy.max(1e-12))`, with `sy` the summed intensity and `smy` the intensity-weighted m/z sum.
- Reproduced (release CLI, hand-written centroid mzML, 64-bit arrays): a scan (200, 10) (300, 0) (400, 30): `mzlab-cli spectrum get F --scan N --json --cache DIR` gives `"points":[[0,0],[200,10],[400,30]]`. With (300, -5): `[[7500000000000000000000000000,-5],[200,10],[400,30]]`. Zero intensities are common in profile and padded data; negative ones in baseline-subtracted files.

**Done means.** 1. When the cell sum is not positive the m/z is the plain mean of the m/z of the cell (state the rule in the code and in the area doc); cells with a positive sum keep their bytes. 2. Tests that fail today: the two scans above return m/z 300 with intensity 0 and -5, and no m/z of 0 or above the scan range; grep the siblings of the pattern (`/ sy.max(`, `.max(1e-12)`) in `crates/mzlab-core/src` and list each as fixed or fine in the PR body. 3. Parity: the route is shared; add the zero-intensity scan to `parity_routes.rs` (`.wasm` = app) and a CLI test. 4. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`motore`: 2,400,225 of 2,450,000 B.)

**Out of scope.** Refusing or filtering negative intensities (the user decides); the `mode=sum` cell cap.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
