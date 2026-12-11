Read docs/coda/BRIEF.md.

# READ-SAME-RESULT: same results from the vendor file and from its msconvert mzML

**Goal.** `tools/valida/same_result.py ITEM... --out report.json` (reference-library items, `tools/library.py fetch`) runs the same mzLab analysis twice on one run, once on the vendor file (`.wiff`/`.wiff.scan`, `.raw`) and once on the msconvert mzML of the same run (`msconvert-default` and, for Thermo, `vendor-centroid`), and compares the results: for MRM and SIM files the integrated peak areas and retention times per sample and transition; for full-scan and high-resolution files the feature table (m/z, RT, height, area) with default parameters. It writes one row per run with counts (equal, different, only on one side) and the largest relative difference, plus `report.md` for the paper's supplement.

**Why.** Paper study of 10 Dec 2026: ThermoRawFileParser's main evidence was that downstream results do not change with the converter. The reader comparison (WIFF-PWIZ-REPORT) shows equal data points but different header fields; this shows whether those header differences change any result a user sees. It is the cheapest strong evidence the preprint lacks.

**Read first.** `grep -n 'library\|quant\|feature' docs/agenti/INDICE.md` and those area files; `docs/agenti/reference-library.md`; `tools/validate_feat.py` and `tools/valida/` for the style of a validation tool; the `quant` and `feat` commands in `docs/agenti/cli.md`.

**Scope.**
- Only `mzlab-cli --json` routes: no new analysis code. If a route cannot take an mzML where it takes a vendor file (or the reverse), that is a parity gap: fix it in Rust in this PR or open a follow-up row.
- Tolerances are parameters with defaults printed (default: exact). Every difference is listed with its cause when known (for example an extra last cycle in a trace).
- The report holds counts and relative differences only; real values stay in `mzlab-dati` (the owner's results go to `preprint/03 Risultati` there).

**Done means.** 1. Tests on synthetic pairs written with `MzmlWriter`: identical, one shifted peak, one missing trace. 2. Same input, same `report.json` bytes. 3. Run on every library item that has an msconvert variant, result summary (counts only) in the PR body. 4. `python3 tools/pre_pr.py` green.

**Out of scope.** Comparing with other programs (QUANT-COMPARE, FEAT-COMPARE-MIX); running msconvert.

**Follow-ups.** Closing step of the brief.
