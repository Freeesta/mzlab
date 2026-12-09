Read docs/coda/BRIEF.md.

# WIFF-PUBLIC-SET: A list of public QTRAP .wiff datasets, with checksums and a download script

**Goal.** `wiff_public.json` (new, in a `valida` folder of `tools/`) lists public SCIEX `.wiff`/`.wiff.scan` files from QTRAP instruments other than the 3200 (4000, 4500, 5500, 6500, 7500): repository, accession, file name, instrument model, scan modes (MRM, full scan, product ion, EPI), size, licence, SHA-256. `tools/valida/wiff_public.py --out DIR` downloads them and checks the hashes; `--dry-run` prints the plan.

**Why.** Stage 2 of `docs/studies/PUBLICATION_ROADMAP.md` needs at least 30 files from at least 3 models. Panorama Public, MetaboLights, PRIDE and MassIVE host such files. Cloud sessions cannot reach these sites; the download runs on the owner's computer through Remote Control, after the owner approves.

**Read first.** `docs/agenti/wiff.md`, `docs/agenti/wiff-variants.md`, `docs/studies/rosina/SHEET_SCIEX.md`, `docs/studies/rosina/SOURCES.md`, the vendor coverage table added by the vendor reading PR (search `coverage` in `docs/agenti/INDICE.md`).

**Done means.** 1. At least 30 files from at least 3 models, smallest first, total size printed; files already in the coverage table are marked. 2. The script uses the standard library only, resumes, and never writes into the repository. 3. A test checks the manifest schema and the dry run with no network. 4. If the list cannot be built from here, write the search steps and the candidate accessions in the PR and ask the coordinator for a Remote Control run.

**Out of scope.** Comparing the files (WIFF-PWIZ-REPORT).

**Follow-ups.** Closing step of the brief.
