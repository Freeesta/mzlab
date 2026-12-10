Read docs/coda/BRIEF.md.

# MANINT-FOLLOW-SHAPE: shape similarity of a followed window

**Goal.** When a manual window is applied to the other samples (`follow`), add to each row a number that says how much the peak found there looks like the peak of the source window: the correlation of the two traces inside the window after aligning the apexes and scaling the heights. The Manual integrations table shows it as a column and can be sorted by it, so the few samples where an interference changes the peak come first.

**Why.** Today the origin says `applied`, `shifted`, `too_far` or `no_peak` (`crates/mzlab-core/src/manint_follow.rs`), which is about position only. A co-eluting shoulder keeps the apex in place and passes unseen. Idea 1a of `docs/studies/CROSS_FIELD_IDEAS_2026_12.md` (the per-station coherence residual of seismic record sections); the cross-correlation search itself is not taken, the apex rule stays.

**Read first.** `docs/agenti/transitions.md` (manual integrations, follow), `docs/agenti/data-integration.md`, `crates/mzlab-core/src/manint_follow.rs`, `crates/mzlab-core/src/manint.rs`.

**Scope.**
- Rust: `shape` in 0..1 on the followed rows (source trace resampled on the target times, apex aligned, baseline as the window says); empty for `no_peak` and for the source row itself. It is evidence, never "good" or "bad": no default threshold, no colour by value. Say the number of points used; under a minimum of points the cell is empty with the reason.
- The same field in `api/manfollow`, the app op and the CLI table (`--json` stable key, schema updated with its tool), the table text, Excel and CSV (column added at the end, older sessions export as before).
- Parity test with synthetic traces: same peak shifted (near 1), peak with a shoulder (clearly lower), too few points (empty).

**Done means.** The column shows and sorts in site and app, the CLI prints the same bytes; `python3 tools/pre_pr.py` green.

**Out of scope.** Changing how the window is placed; blocking a followed window; a stacked view of all samples (follow-up if wanted).

**Follow-ups.** Closing step of the brief.
