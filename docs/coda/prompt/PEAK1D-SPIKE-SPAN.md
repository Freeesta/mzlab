Read docs/coda/BRIEF.md.

# PEAK1D-SPIKE-SPAN: one spike makes `peak1d::peaks` lose the real peaks of the trace

**Goal.** A candidate that fails the gates (too few points, S/N under the minimum) removes only its own width from the search, not the whole span around it, so the real peaks of the trace are still found and the rejected candidate is counted.

**Why.** AUDIT-A, S1, reproduced on `origin/main` fef1f149. `peaks_basis` (`crates/mzlab-core/src/peak1d.rs:251-302`) starts with one span, the whole trace, takes the highest candidate of each round, removes its span (`:283`) and, when the candidate is not `ok` or its S/N is low, does `continue` (`:284-286`): the span is gone with everything in it. Measured on a synthetic trace with two Gaussian peaks (2e4 at 2.0 min, 1e4 at 4.0 min) and a one-point spike at 5.0 min, `smooth` 3, `min_points` 5 (the DAD values): spike 3e4: 1 peak, the one at 4.0 is lost; spike 1e5: 0 peaks. With `smooth` 1 any spike above the peaks gives 0 peaks. Callers: `crates/mzlab-feat/src/transitions/text.rs:172` (`chrom.transitions` without an RT; defaults at `:47-50`) and `crates/mzlab-core/src/wiff/dad_peaks.rs:93`. An electrospray spike or a detector glitch is common in real traces.

**Read first.** `crates/mzlab-core/src/peak1d.rs` (`find_peak_basis`, `peaks`, `peaks_basis`) and its tests, the two callers above; `grep -n 'peak1d' docs/agenti/mappa.md` after `python3 tools/indice.py`.

**Done means.** 1. Reproduce first: unit tests with the trace above (spike 3e4 and 1e5, `smooth` 3 and 1) asserting both peaks at 2.0 and 4.0; they fail today. 2. A rejected candidate cuts only its own extent (`left..right`, at least its apex point) and the two sides go back to the spans, as an accepted peak does; the loop still ends (each round removes at least one point: a test with a trace of only spikes returns no peak and ends). 3. The answer for traces without a rejected candidate is byte-identical (goldens of `chrom.transitions` and of the DAD peaks unchanged); `max` still caps the output, highest first. 4. The rejected candidates are counted and reach the output of the callers that have a log or evidence field (the user sees that a spike was skipped); if a caller has none, say so in the PR body, do not add a new schema key without the catalog step. 5. One test per caller on a synthetic trace with a spike. 6. Parity site (.wasm) = app = CLI on the `chrom.transitions` case, the wasm leg failing, not skipping, in CI; module size before and after in the PR body (`rotte` must not grow).

**Out of scope.** Spike removal as a filter of the trace, the smoothing kernel, `find_peak` at a given RT, the feature detection of `mzlab-feat`.

**Follow-ups.** Closing step of the brief.
