Read docs/coda/BRIEF.md.

# FIELDS-USE-READER: the fields use the common reader and field

**Needs first.** TEXT-READ-CORE, NAMES-ONE-SEARCH, FIELD-COMPONENT merged. Split in two PRs if the diff grows: (a) search box + calculator, (b) Extract ions + Quick draw + Ion formula + Build a formula.

**Goal.** Replace the guessers in the page with `read/1`: `ricClassify` (`ricerca.js`), the expression/formula decision and parser of `calcola.js`, `looksLikeSmiles` / `isStructureText` (`disegno-cerca.js`), the name lookup of `xic-nomi.js` + `liste-nomi.js`, and the formula reading behind "Build a formula" (`tavola-periodica.js`; its click-to-add-atom tokenizer may stay). Each field asks only for the kinds it accepts (`want`). Same name now works in every field (one name source). Arithmetic also works in the search box (`305.12-18.011`).

**Rules.** Do not duplicate the search-box thread's features (jump to m/z/RT, XIC of adducts, isotope profile, PubChem/BioTransformer actions): build on them. Show every reading when the text is ambiguous; the user picks.

**Read first.** `docs/agenti/xic-discard.md`, `docs/agenti/data-3200.md` (calculator), `docs/agenti/periodic-table.md`, `mzlab/web/ricerca.js`, `calcola.js`, `xic-nomi.js`, `disegno-cerca.js`.

**Done means.** No type guessing left in JS for these fields; `tests/test_calcola.py` moved to a Rust test or deleted with its cases covered in Rust (list in PR); e2e updated and listed.

**Out of scope.** Anything not named in the goal; defaults not named here.

**Follow-ups.** Closing step of the brief.
