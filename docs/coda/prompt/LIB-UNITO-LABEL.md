Read docs/coda/BRIEF.md.

# LIB-UNITO-LABEL: name of the in-house standards library package

**Goal.** The library catalogue (`tools/librerie_catalogo.json`, id `unito-standard`) shows the package of the 61 `MSBNK-UniTO-*` MassBank records as "UniTO standards", and `THIRD-PARTY-LICENSES.md` calls them "Spectra of the standards of the University of Turin". The owner's standing rule is not to name the university in public files unless he decides otherwise. The CC BY 4.0 licence asks for the authors and the accession of each record, which the package already keeps; it does not ask for the institution in the package name.

**Read first.** `docs/agenti/libraries.md`, `tools/librerie_catalogo.json`, `THIRD-PARTY-LICENSES.md`.

**Needs the owner.** Keep the current name, or rename the package (for example "In-house standards (MassBank MSBNK-UniTO)") and the THIRD-PARTY row. The accession prefix `MSBNK-UniTO` and the AUTHORS lines of the records are MassBank data and are never edited.

**Do, once decided.** Change the display name in the catalogue and the THIRD-PARTY row; check every place the name appears in the interface (`lang/` keys, tests that pin it) and the catalogue tests.

**Done means.** One name everywhere; `python3 tools/pre_pr.py` green; tests that pin the name updated and listed in the PR.

**Out of scope.** The records themselves.

**Follow-ups.** Closing step of the brief.
