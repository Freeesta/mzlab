Read docs/coda/BRIEF.md.

# THERMO-PARENT-LOOKUP: Thermo: the parent-scan lookup is not a walk of the whole run

**Goal.** Finding the parent scan of an MSn scan costs O(1) per scan in the Thermo `.raw` reader, and the SRM-from-scans wrapper does not search its transition list per point.

**Why.** On a run with no scan of the level above (SRM-only TSQ, PRM-only) every scan walks all the scans before it: n^2/2 row visits per conversion.

**Read first.** `docs/agenti/thermo-speed.md`, `docs/agenti/measurements-speed-raw.md`, `docs/agenti/optimizations-tried.md` (do not redo a discarded route); `crates/mzlab-core/src/rawreader/extra.rs`, `crates/mzlab-lettori/src/srm.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. Read in the code, not measured (no Thermo generator outside the cargo test builders).
- `crates/mzlab-core/src/rawreader/extra.rs:146-149`: for a scan with a precursor, `l.indice[..k].iter().rev().find(|v| v.livello + 1 == level)`. With no such row the whole prefix is visited: 50,000 MS2 scans are 1.25e9 visits.
- `crates/mzlab-lettori/src/srm.rs:147`: `tr.iter().position(..)` for every point of every SRM scan (scans x points x transitions); `:123` clones the whole index (`to_vec()`, strings included) even when no scan is SRM.

**Done means.** 1. Measure first with the bench of `thermo-speed.md` (`thermo_bench`) on a synthetic run of at least 50,000 scans, all MS2, built with the test builders: conversion time with and without the lookup. If the gain is under 1.3x of the conversion, record the numbers as discarded in `optimizations-tried.md` and close the row. 2. Otherwise keep the last-seen index per MS level while the index is built (or a per-level table), and key the transitions by rounded (Q1, Q3, polarity, CE). 3. A test that fails today: a visit count (or a time bound) on the all-MS2 run; the mzML keeps its SHA-256 on every existing Thermo test file, parent ids included. 4. Add the row to `measurements-speed-raw.md`. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`lettori-thermo`: 776,529 of 778,240 B, 1,711 B of room.)

**Out of scope.** `ScanEventTable::get` copies (deferred in `optimizations-tried.md`); new `.raw` versions (RAW-VERSIONS).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
