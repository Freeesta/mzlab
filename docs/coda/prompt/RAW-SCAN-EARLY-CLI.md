Read docs/coda/BRIEF.md.

# RAW-SCAN-EARLY-CLI: CLI route for the early scan of a vendor file

**Goal.** The early scan of a vendor file (`mzlab_core::early_scan::bytes`, `rawreader::first` for a `.raw`) exists in the site (`native_early_scan`, `early_first`) and the app (`natscan`) but has no CLI route. Add one for agents, e.g. `mzlab-cli raw info FILE --tic --scan apex|K|@RT` that adds to `raw-tic/1` (or a new `raw-scan/1`) the head of `early_scan/1` and the m/z and intensity arrays, `--json` with stable keys, no index built and no hash; list it in the agent catalogs (`docs/agenti/cli-agenti.md`, catalog guards at 34,000 B and 20,500 B not raised). Parity test: the CLI arrays equal `early_scan::bytes` of the reader for the same scan on the synthetic `.raw`.

**Read first.** The files named in the goal and their area file under `docs/agenti/` (written by PR 4682).

**Done means.** Done when the parity test and the catalog checks are green. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
