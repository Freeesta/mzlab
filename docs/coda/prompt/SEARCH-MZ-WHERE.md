Read docs/coda/BRIEF.md.

# SEARCH-MZ-WHERE: where is this m/z in the open files

**Goal.** `m/z 305.12` today opens one XIC. A chemist first wants to know *where* it is. Add a group "In the open files" under a typed m/z (or a formula/name ion): one row per open file with apex RT, apex intensity, number of MS1 scans above the noise, and the MS2 scans whose precursor is within tolerance (count + first RT). Click a file row: XIC of that file with the cursor on the apex; click the MS2 count: the MS2 spectrum nearest the apex. Files without signal are listed as "not found (max < noise)", never hidden. With a spectrum panel open, also "in this spectrum: 305.1229 (−1.6 ppm), 12 % of base peak".

**Examples (invented).** `m/z 305.1234 5 ppm` -> `A_01 · apex 4.21 min · 3.1e5 · 2 MS2`; `C9H8O4-H` -> the same for the ion m/z.

**Where.** Rust route `mz-where/1` over the scan index already in the engine (OPFS in the site, files in the app): one pass per file, tolerance from the reader (`5 ppm`, `±0.01`) or the default (5 ppm HR, ±0.5 LR, printed in `params`). Must not read whole files twice: reuse the XIC extractor; measure time on a large synthetic file and put it in the PR. CLI: `mzlab-cli raw where FILE... --mz X [--ppm N] --json` (exit 0 found, 2 found nowhere, 1 error), catalog words `where is this mass`, `which sample has`.

**Read first.** `mzlab/web/ricerca.js`, `mzlab/web/rust-scans.js`, `docs/agenti/xic-discard.md`, `crates/mzlab-cli/src/catalog/related_rows.rs` (`raw ms2`, `raw xic`), `docs/agenti/cli-agenti.md`.

**Done means.** Parity test site/app/CLI on synthetic files (`tools/dati_sintetici.py`) with a known apex; e2e: typing an m/z with two files open shows two file rows and the click opens the XIC at the apex; time on a 500 MB synthetic file stated.

**Out of scope.** Product-ion search inside MS2 (SEARCH-MS2-FRAGMENT).

**Follow-ups.** Closing step of the brief. Estimated cost: medium.
