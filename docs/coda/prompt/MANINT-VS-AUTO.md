Read docs/coda/BRIEF.md.

# MANINT-VS-AUTO: a manual integration next to the automatic one

**Goal.** For every manual window of the Manual integrations table, also give what the automatic integration finds at the same place on the same trace: its area, its start and end, and the difference from the manual area in percent. The manual area stays the result; the automatic one is evidence of how much the hand changed it.

**Why.** Manual integration is where operators differ and nobody measures by how much. The windows are already a layer apart from the file (session, undo); what is missing is the comparison. Idea 1b of `docs/studies/CROSS_FIELD_IDEAS_2026_12.md` (the edit decision list of video editors).

**Read first.** `docs/agenti/transitions.md` (manual integrations, `manint_auto.rs`), `docs/agenti/data-integration.md` (automatic edges, baseline modes), `docs/agenti/calibration.md` (`quant.curve`, logged exclusions), `crates/mzlab-core/src/manint.rs`.

**Scope.**
- Rust: for each manual row run the low-resolution automatic integration (`peakq_lrauto`, the numbers of the peaks window, logged) on the window widened by its own width per side; take the automatic peak whose apex is inside the manual window. Fields `auto_area`, `auto_start`, `auto_end`, `auto_diff_pct`; no automatic peak there = the state, not zero. Rows that are already automatic (`org`) get nothing.
- Site, app and CLI table (`--json` stable keys, schema updated with its tool); columns off by default in the card, on from its column menu; Excel and CSV add them at the end only when shown. A summary line: number of rows, median and largest absolute difference.
- `quant.curve`: when the input table has both areas, `--set area=auto` fits on the automatic ones, so two runs show how R2 and the concentrations move; the default stays the manual area.
- Parity test with synthetic traces: clean peak (difference near 0), peak with a shoulder cut by hand (large difference), no peak.

**Done means.** The columns and the summary are the same bytes in site, app and CLI; the two `quant.curve` runs differ as expected on the synthetic set; `python3 tools/pre_pr.py` green.

**Out of scope.** Changing any saved area; naming operators; an audit trail format.

**Follow-ups.** Closing step of the brief.
