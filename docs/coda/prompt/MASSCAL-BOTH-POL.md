Read docs/coda/BRIEF.md.

# MASSCAL-BOTH-POL

**Goal.** The «Check calibration» panel of the TIC right-click shows both polarities of a file that switches polarity.

**Why.** Since POLARITY-MIXED-WARN, `massacc/1` gives one entry per polarity for a switching file (same `file`, `polarity` 1 and -1). `mzlab/web/masscal.js` reads only `j.files[0]`, so the second polarity is computed but never shown.

**Read first.** `mzlab/web/masscal.js` (`rep = j.files && j.files[0]`), `docs/agenti/qc-mass.md` (Polarity switching), `tests_e2e/e2e_masscal.py`, `tools/dati_sintetici_massa.py`.

**Scope.** A polarity switch (two chips, positive first) in the panel when `files` has two entries; summary, table, charts and CSV follow the chosen one; CSV file name carries the polarity. Labels through `lang/` keys. Synthetic switching file in `tools/dati_sintetici_massa.py` and an e2e case.

**Done means.** e2e passes on the synthetic switching file; single-polarity files look exactly as before; `python3 tools/pre_pr.py` green.

**Out of scope.** The engine (`massacc`), the Flow view.

**Follow-ups.** Closing step of the brief.
