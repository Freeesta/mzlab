Read docs/coda/BRIEF.md.

# ROLE-WORDS-UI: Edit the role words of a lab in the Data view

**Goal.** A small editor in the Data view (sample table) where the user writes the role words of the lab (`dark: dc, dk`), so the page posts the `model` op with `roles` and shows each use with its word.

**Why.** ROLE-WORDS-CLI built the rule (`samples::RoleWords`, `sample table --role`, the `roles` key of `api/samples/model`, lazy `.wasm` `rolewords`) but no page sends `roles` yet.

**Read first.** `docs/agenti/role-words.md`, `mzlab/web/rust-rolewords.js`, the samples table of the Data view (`grep -n 'samples-table' docs/agenti/INDICE.md`).

**Done means.** 1. The words are typed per role (labels through `lang/` keys), kept with the project, sent as `roles`. 2. The `role_words` log shows as the evidence of each role (the highlighted span, as the built-in words). 3. An e2e test posts words and reads the roles. 4. No growth of `rotte`.

**Out of scope.** Changing the rule or the built-in words.

**Follow-ups.** Closing step of the brief.
