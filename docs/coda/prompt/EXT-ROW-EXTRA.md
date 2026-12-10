Read docs/coda/BRIEF.md.

# EXT-ROW-EXTRA: keep the site `.raw` index fast after PR 4515

**Goal.** After PR 4515, `ExternalReader::row_extra` must ask the module for the light extras (`Reader::row_extra` of the module's reader) instead of the whole trailer, so the site index of a `.raw` does not pay for the userParams no row reads.

**Read first.** PR 4540 (site keeps activation, window and trailer), `external_parity.rs`, the project file `raw-readers-report/EXT-ROW-EXTRA.md`.

**Done means.** `external_parity.rs` still passes and the site index time of a synthetic 30,000-scan `.raw` is back to its level before PR 4540 (measure and state both). `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
