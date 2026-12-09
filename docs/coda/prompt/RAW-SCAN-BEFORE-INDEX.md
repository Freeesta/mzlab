Read docs/coda/BRIEF.md.

# RAW-SCAN-BEFORE-INDEX: the first spectrum does not wait for the index

**Goal.** Study and measures: `docs/studies/THERMO_OPEN_STUDY.md` (owner, 9 December 2026: opening a Thermo `.raw` must be faster than in the vendor's programs). The TIC of a vendor file is on screen while the index builds (the provisional TIC panel, `docs/agenti/tic-provisional.md`, PRs 4502 and 4516), but a click on it answers nothing until the index is ready. One scan of a vendor file is one seek and one decode (`Reader::scan`, well under a millisecond per scan on a `.raw`). Serve the spectrum of a scan straight from the reader while the index of that file is not ready, with the same answer the index route gives afterwards (`scanbin` / `/api/spectrum`: same points, same header fields), so the view does not change when the index arrives.

**Read first.** `crates/mzlab-desktop/src/rpc.rs` (`scanbin`, `specexact`, `mzmlroute`), `crates/mzlab-core/src/source.rs` (`scan_text`), `crates/mzlab-core/src/mzidx_reader.rs` (`spettro`: the scan as the index holds it), `crates/mzlab-rawscan-wasm/`, `crates/mzlab-lettori-wasm/`, `docs/agenti/raw-access.md`, `docs/agenti/mzidx.md`.

**Choices already made.** The reader used for the answer is a second opening of the file (a reader does not cross threads; the index build keeps its own), closed when the index is ready. The first scan of the file is shown without a click, as the vendor's programs do. Centroid choice of the list row is respected (`readers_centroids`).

**Done means.**
- App, site and CLI give, for scan `k` of a vendor sample with no index, the bytes the index route gives once the index exists: a parity test compares the two answers for every scan of the made-up reader (`crates/mzlab-core/tests/fake_reader`: empty scans, 64-bit intensities, arrays of unequal length, profile and centroid) and on the `.raw` corpus when present. The CLI route is `raw scan` without `--cache` (already there: say in the PR what it shares with the new path).
- e2e with a slowed index: click on the preview TIC, the spectrum appears before the index is done; when the index arrives the spectrum is not redrawn differently.
- Time from click to spectrum measured in the PR body on a file of at least 100 MB (synthetic is fine).
- `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
