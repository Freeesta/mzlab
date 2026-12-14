Read docs/coda/BRIEF.md.

# WIFF-EPI-TIC: write the TIC chromatogram for SCIEX enhanced product ion (EPI) files

**Goal.** A cross-check against msconvert on a 3200 QTRAP file acquired in enhanced product ion (EPI) mode found that mzLab reads every spectrum and every chromatogram of that file identically to msconvert, except one: msconvert writes a TIC chromatogram for it and mzLab does not. Every other 3200 QTRAP mode checked (MRM, SIM, Q1 positive and negative, EMS) has its TIC. Make EPI files get the same TIC, with the same values, in site, app and CLI.

**Read first.** `docs/agenti/INDICE.md` (find the SCIEX/wiff reader and mzML writer areas), `docs/agenti/reference-library.md`, `docs/agenti/test.md`.

**Reproduce.** `python3 tools/library.py fetch NAME --with-conversions` with the 3200 QTRAP EPI file of the private reference library (list: `python3 tools/library.py list`; if the cloud cannot reach the private release, ask the coordinator to run the check from the Mac). Open it with `mzlab-cli` and with the site reader, list its chromatograms, compare with the msconvert mzML of the same file (`msconvert-default`). Do not copy m/z, retention times, intensities or sample names into code, tests, commits or PR text.

**Do.**
1. Find why the TIC is missing for EPI (the reader probably builds the TIC only for the scan types it knows, or drops it when the file has one experiment with many MS2 scans). Fix it in Rust, once, so the site (`.wasm` + OPFS) and the app (native + CLI) agree byte for byte.
2. The TIC values must equal the msconvert ones (sum of the spectrum intensities per scan, as for the other modes). If they differ only by msconvert's own convention, log the convention in the PR and follow the msconvert one.
3. Add a parity test on a synthetic EPI-like file (use `tools/dati_sintetici.py`; invent values) that checks the TIC exists, its length equals the number of scans and the mzML output is indexed and identical in site, app and CLI.
4. If the CLI has a chromatogram listing (`--json`), make sure the new TIC shows there with stable keys; update catalogs only with their tools.

**Done means.** An EPI file shows a TIC chromatogram in site, app and CLI; its values match msconvert on the library file (checked, numbers kept out of the repo); `python3 tools/pre_pr.py` green; the PR body identifies the task and issue as specified in the brief.

**Out of scope.** Other scan types, other vendors, changing existing TIC values for modes that already have one.

**Follow-ups.** Closing step of the brief.
