Read docs/coda/BRIEF.md.

# ZIP-OPEN: open spectrometry files inside a .zip (site, app, CLI)

**Goal.** Open spectrometry files inside a .zip: local decompression in the browser (no upload), app and CLI, same Rust logic, parity test byte for byte. Reuse the inflate already in the engine and the zip reader of `importa-dati`/`esporta-dati`; no new library. Keep the entries the readers know (mzML, raw, wiff + wiff.scan, Agilent/Bruker .d folders kept together), refuse unsafe names, stream entry by entry into OPFS (site) or a temp dir (app/CLI), size limit with a clear `err.*` message. A zip with no known file says: "This .zip holds no mass-spectrometry file we know: <first names>". CLI route with `--json`, stable keys, distinct exit codes, `--dry-run` listing the entries, listed in the agent catalogs.

**Read first.** `docs/agenti/cli-agenti.md`, the zip reader of `importa-dati`/`esporta-dati`, `tools/dati_sintetici.py`.

**Done means.** Tests on synthetic zips: nested folders, a zip bomb, a zip with only text; the "unzip it" notice is replaced; `python3 tools/pre_pr.py` green.

**Out of scope.** Other archive formats.

**Follow-ups.** Closing step of the brief.
