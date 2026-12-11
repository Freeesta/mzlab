# SEARCH-ION-ANSWERS: parts

The full prompts of the rows merged into `SEARCH-ION-ANSWERS` on 11 Dec 2026, unchanged. The prompt is `docs/coda/prompt/SEARCH-ION-ANSWERS.md`.

## SEARCH-NAME-ADDUCT: a compound name or SMILES with an adduct reads as an ion

**Goal.** Today a formula with an adduct (`C15H12N2O+Na`) gives the ion, and a name (`carbamazepine`) gives its XIC at `[M+H]+` only. Let names and SMILES take an adduct and the charge, as typed by a chemist:
- `carbamazepine M+Na`, `[M+Na]+ carbamazepine`, `M+Na carbamazepine` -> name, formula, m/z of that ion, XIC, pattern, table rows;
- `carbamazepine 2M+H`, `... M+2H` once FORMULA-GRAMMAR is merged (same grammar);
- `caffeine` alone -> the common adducts of the polarity of the files (as a formula does), not only `[M+H]+`;
- a SMILES (`CC(=O)Oc1ccccc1C(=O)O`) -> its formula (the engine's `smiles` reader used by Draw) and the same rows as the formula, with a "from SMILES" chip;
- two names that tie -> both rows, never a silent choice.

**Where.** Rust: the reader of TEXT-READ-CORE gets a `name_ion` reading (name span + adduct span) on top of the name index of #4352 (`molecules` + contaminant lists); SMILES through the existing reader (`looksLikeSmiles` in `disegno-cerca.js` is JS: move the test to Rust, it is the same guess). Rows from `search/1` if SEARCH-ROUTE-CLI is merged. CLI: `mzlab-cli search 'caffeine M+Na' --json`.

**Read first.** `mzlab/web/ricerca.js` (`ricForWord`, `ricForFormula`), `mzlab/web/disegno-cerca.js`, `docs/agenti/molecules.md`, the PR of #4352, `docs/coda/prompt/FORMULA-GRAMMAR.md`.

**Done means.** Parity test on ≥ 20 invented-but-real-chemistry cases (public compound names are fine; no lab data); e2e: `caffeine M+Na` shows the ion row with its m/z first; SMILES row shows the formula; the ambiguity rule written in `docs/agenti/text-read.md`.

**Out of scope.** Online lookup of names not in the built-in database (owner decision still open: PubChem stays a link).

**Follow-ups.** Closing step of the brief. Estimated cost: medium.

## SEARCH-MS2-FORMULA: formulas in the MS2 fragment search

**Goal.** `frag C7H7+` and `nl CO2` in the search box and `raw ms2 find --product/--loss` accept formulas, read by the common reader `read/1`, and send numbers to `op=find`.

**Scope.** Resolve the formula words to numbers with the reader in the page and in the CLI, the same numbers in both. Never add the formula parser to the `rawms2` module; keep it under its `.wasm` cap.

**Read first.** `docs/agenti/raw-ms2.md` (`find`), `docs/agenti/text-read.md`, `ricerca-frammento.js`, `crates/mzlab-cli/src/raw_ms2_cmd.rs`.

**Done means.** A parity test site = CLI on 6 queries. `python3 tools/pre_pr.py` green.

**Out of scope.** The engine route.

**Follow-ups.** Closing step of the brief.

## SEARCH-MZ-IN-SPECTRUM: is this m/z in the spectrum on screen?

**Goal.** The last paragraph of SEARCH-MZ-WHERE was left out. With a spectrum panel open, a typed m/z (or formula ion) also says whether the spectrum holds it: "in this spectrum: 305.1229 (-1.6 ppm), 12 % of base peak", or "not in this spectrum".

**Scope.** Logic in Rust: a small op of `/api/rawscan` or `/api/specpeak` on the peak table already open (nearest peak within the tolerance, ppm error, percent of base peak). The page shows one more row in the "In the open files" group of `mzlab/web/ricerca-dove.js`; a click moves the spectrum cursor to the peak. Parity site/app/CLI (`spectrum get` or `raw scan` gets the same answer with `--mz`).

**Read first.** The area file under `docs/agenti/` of the code it touches and the files named in the goal.

**Done means.** A test on a synthetic spectrum with a known peak and ppm error; an e2e with a spectrum panel open. `python3 tools/pre_pr.py` green.

**Out of scope.** Product-ion search.

**Follow-ups.** Closing step of the brief.
