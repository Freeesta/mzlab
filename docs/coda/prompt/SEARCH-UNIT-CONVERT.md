Read docs/coda/BRIEF.md.

# SEARCH-UNIT-CONVERT: the conversions a lab does, typed in the search box

**Goal.** Raycast and Spotlight answer `10 km in mi`. A chemist needs concentrations and molar mass, so the answer must know the compound:
- `10 ng/mL caffeine in nM`, `10 ppb C8H10N4O2 to µM` -> `51.5 nM` with the molar mass used (average, from the formula or the name of the built-in database) shown;
- `ppb`, `µg/L`, `ng/mL`, `mg/kg`, `nM`, `µM`, `pmol/µL` among themselves (water assumed for ppb, written in the row);
- `dilute 1 mg/mL to 10 ng/mL in 1 mL` -> volumes of stock and solvent (C1V1 = C2V2), also serial steps `in 3 steps`;
- `5 µL/min 2.1 mm` -> linear velocity; `min to s`, `Da to mDa` (small set, no general unit engine).
Every row shows the formula used and copies the value.

**Where.** Rust module in `mzlab-core` (units table + molar mass from the existing formula code; average mass, not monoisotopic: say which in the row), route `convert/1`, CLI `mzlab-cli ion convert TEXT --json` (exit 0, 2 unknown unit). Reading `conversion` in the reader of TEXT-READ-CORE. Name -> formula through the name index of #4352.

**Read first.** `mzlab/web/ricerca.js`, `mzlab/web/calcola.js`, `docs/agenti/molecules.md`, `docs/agenti/number-fields.md`.

**Done means.** Parity test on ≥ 25 invented cases (each unit pair, one dilution, one ambiguous unit that must answer with both readings); e2e: the first row of `10 ng/mL caffeine in nM` is the value with its molar mass.

**Out of scope.** Currency, dates, general physics units.

**Follow-ups.** Closing step of the brief. Estimated cost: small-medium.
