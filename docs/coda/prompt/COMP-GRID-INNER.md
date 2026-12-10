Read docs/coda/BRIEF.md.

# COMP-GRID-INNER: formula search without the carbon loop

**Goal.** `compose` (`crates/mzlab-core/src/composition.rs`) answers several times faster with the same bytes. A table of thousands of features asks one composition per row.

**Why.** Engine audit (`docs/studies/ENGINE_AUDIT_2026_12.md`, 4.1). Measured natively: 200 m/z from 150 to 890 with the default elements at 5 ppm take 3.06 s, about 15 ms each. The grid of the other elements has 59,136 rows; cutting rows over the ion mass changes nothing (they already cost one comparison). The time is the loop `for cm in clo..=chi` inside each row: about 17 carbon counts, three hydrogen counts each, about a million tests per call. Checking only the nearest hydrogen count when the tolerance is under 0.25 Da is exact (the neighbours are at least half a hydrogen mass away) and gave 2.59 s.

**Read first.** `composition.rs` (`compose`, the loop that fills `hits` and `rows`), `composition/grid.rs`, `tests/composition_cut.rs` (the `uncut` switch proves a cut loses nothing: use the same pattern), `tests/composition_parity.rs`, `docs/agenti/wasm-caps.md`.

**Scope.**
- The idea: with `r` the mass left for C and H, `r = 12 c + h m_H`, so `h` times the hydrogen mass defect (0.00782503) equals the fractional part of `r` plus a whole number. Only a few `h` per row can hit, and each gives one `c`. Enumerate those candidates with a margin, then run the existing floating-point test unchanged on each `(c, h)`, and push hits in the order the loop pushes them today (carbon rising, then the hydrogen offsets). A candidate list that is a superset keeps the answer identical.
- Keep the old loop behind `Opts::uncut` (test only), so `composition_cut.rs` compares both on every grid; extend its states with tolerances above 0.25 Da and charges 2 and 3, where the margin matters.
- A timing line for `docs/agenti/measurements-speed.md` (same 200 m/z, before and after, native `--profile cli`).
- Module sizes: `motore` and `rawcomp` carry this code; read the CI size lines and stay inside the per-PR growth rule.

**Done means.** `composition_cut`, `composition_parity`, `composition_route_parity`, `composition_ions` green; at least 3x on the measure above, else say what was measured and stop; `python3 tools/pre_pr.py` green. Same code in site, app and CLI: no new route.

**Out of scope.** The scoring of the candidates; the element defaults.

**Follow-ups.** Closing step of the brief.
