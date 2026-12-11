Read docs/coda/BRIEF.md.

# GNPS-RAW-CHECK: open the Thermo files that the GNPS2 Dashboard cannot

**Goal.** The GNPS2 LCMS Dashboard example page (11 Dec 2026) lists seven public Thermo `.raw` files; four are marked "no spectra" by its server-side converter (Orbitrap Ascend, a 2025 Q Exactive, an "Exploris 240", an Astral "status only"), three work there (Astral, Astral DDA TMT 880 MB, Exploris 480). The reference library has no Astral or Ascend file. Find out whether mzLab reads all seven, fix what it does not, and keep the files as references. Context: `docs/studies/COMPETITORS_2026_12.md`.

**Read first.** `docs/agenti/reference-library.md`, `docs/agenti/reader-coverage.md`, `vendor/opentfraw/MODIFICHE-MZLAB.md`.

**Needs the owner's Mac.** MassIVE is blocked from the cloud. A Remote Control session on the Mac, with the owner's yes to download: datasets MSV000097196, MSV000101817, MSV000101358, MSV000101671, MSV000097281, MSV000101852, MSV000096674 (the exact paths are the USIs on https://dashboard.gnps2.org/). FTP location from `https://massive.ucsd.edu/ProteoSAFe/proxi/v0.1/datasets/<ID>`.

**Do.**
1. Check each dataset's license (MassIVE page). Only CC0, CC-BY or CC-BY-SA enter the library (`docs/agenti/reference-library.md`); others are tested on the Mac and not kept.
2. `python3 tools/library.py add` each kept file, then the two msconvert conversions (`msconvert-default`, `vendor-centroid`) in Docker on the Mac.
3. Open each file with `mzlab-cli` (info, convert to mzML) and compare with msconvert using `python3 tools/reader_coverage.py references`. Record format version and instrument model.
4. For every file that fails or differs: fix the reader in Rust (`vendor/opentfraw`) with a synthetic test, same bytes in site, app and CLI; compare with what upstream `opentfraw` 4.0.0 says it fixed for version 66 (ETD/EThcD, Ascend) before writing new code. A large fix gets its own row.
5. Update `docs/reader-coverage.md` with its tool. No m/z, RT or sample names in the public repo.

**Done means.** Seven files tried, the kept ones in the library with conversions, a table in the PR (file family, version, mzLab result, msconvert match), readers fixed or rows proposed, `python3 tools/pre_pr.py` green.

**Out of scope.** The mzML/mzXML examples of the page; a USI loader in mzLab.

**Follow-ups.** Closing step of the brief. If mzLab reads files GNPS2 cannot, say so in the PR so the coordinator can tell the owner.
