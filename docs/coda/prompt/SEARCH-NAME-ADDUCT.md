Read docs/coda/BRIEF.md.

# SEARCH-NAME-ADDUCT: a compound name or SMILES with an adduct reads as an ion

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
