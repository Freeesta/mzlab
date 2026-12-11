Read docs/coda/BRIEF.md.

# SEARCH-MS2-FRAGMENT: find MS2 scans by product ion or neutral loss

**Goal.** MassHunter, MS-DIAL and mzmine (diagnostic fragment filter) let the user ask "which MS2 spectra contain fragment 91.054" or "which lose 43.990 (CO2)". Do it from the search box:
- `frag 91.0542`, `product 91.0542`, `fragment C7H7+` -> MS2 scans (all open files) with a peak within tolerance, sorted by relative intensity: `file · RT · precursor m/z · 91.0540 (−2.2 ppm) · 35 %`;
- `nl 43.9898`, `loss CO2` -> MS2 scans where precursor − peak = that loss;
- `frag 91.0542 65.0386` -> scans with both fragments;
- click: opens that MS2 spectrum with the fragment marked; an action "XIC of the precursors" opens one panel with all of them.
Minimum relative intensity (default 5 %) and tolerance are parameters, printed.

**Where.** Rust route `ms2-find/1` over the MS2 scans already indexed (`raw ms2` code path); CLI `mzlab-cli raw ms2 FILE... --frag X[,Y] | --loss X [--ppm N] [--min-rel P] --json` (extend the existing command, do not add a new one if `raw ms2` has room in the catalog guard; otherwise a new short command). Reading of `frag`/`nl` keywords in the reader of TEXT-READ-CORE.

**Read first.** `crates/mzlab-cli/src/catalog/related_rows.rs` (`raw ms2`), the `raw ms2` implementation, `mzlab/web/ricerca.js`, `docs/agenti/ms2*.md` (grep INDICE), `docs/coda/prompt/NEUTRAL-LOSS-PAIRS.md`.

**Done means.** Parity test on a synthetic DDA file with planted fragments and losses (one scan with both, one with one, one with none); e2e: `frag` query lists the planted scans and the click opens the spectrum with the mark; LR files work with unit tolerance.

**Out of scope.** Library search (Identification panel), in-silico fragmentation.

**Follow-ups.** Closing step of the brief. Estimated cost: medium.
