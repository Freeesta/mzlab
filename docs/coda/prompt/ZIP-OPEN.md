Read docs/coda/BRIEF.md.

# ZIP-OPEN: open spectrometry files inside a .zip

**Goal.** A .zip holding mzML, .raw, .wiff + .wiff.scan, or Agilent/Bruker .d folders opens like the files inside it. Site (local decompression, no upload), app and CLI, one Rust logic, byte parity test.

**Scope.** Read the central directory; keep entries the readers know (folders of one .d kept together); refuse unsafe names (`..`, absolute paths). Stream entry by entry into OPFS (site) or a temp dir (app, CLI) with a size limit and a clear `err.*` key. A zip with no known file says: "This .zip holds no mass-spectrometry file we know: <first names>". CLI: `--json`, stable keys, distinct exit codes, `--dry-run` that lists the entries, listed in the agent catalogs (mind the 32,000 B guard).

**Read first.** The inflate already in the engine (`docs/agenti/` readers area) and the zip reader of `importa-dati`/`esporta-dati`; no new library. The notice of PR 4458 (zip gets its own notice) is what this replaces.

**Done means.** Tests on synthetic zips (`tools/dati_sintetici.py`): nested folders, a zip bomb, a zip with only text; same bytes in site, app and CLI; the "unzip it" notice replaced. `python3 tools/pre_pr.py` green.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
