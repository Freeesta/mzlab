Read docs/coda/BRIEF.md.

# FORMULA-GRAMMAR: hydrates, isotopes, charged ions and free adduct notation

**Needs first.** TEXT-READ-CORE merged.

**Goal.** `elements::parse_formula` reads elements, counts and round brackets; `embedded_adduct` knows 7 adduct names. Rejected today: hydrates (`CuSO4·5H2O`, also `.` and `*` as the dot), isotopes (`[13C]6`, `[2H]3` and `D`), an ion with its charge in brackets (`[C8H11N4O2]+`, `[M]2+`), multimers and multiple charges written by hand (`[2M+Na]+`, `[M+2H]2+`, `[M+H-H2O]+`), the Skyline notation with labels inside the adduct (`[M6C13+H]+`). Write the grammar down (EBNF in the docs) and extend the one recursive-descent reader so all of these work, with errors that name the span.

**Rules.** Same bytes for every formula that reads today (no change to existing outputs; check with the parity and golden tests). Charge decides the electron mass, as now. A multiplier `2M` scales the neutral before the adduct. Isotope masses from the nuclide table. Free adducts become `formula` readings of `read/1`, route `api/formula` and `ion mz` accept them too.

**Read first.** `crates/mzlab-core/src/elements.rs`, `formula_any.rs`, `adduct_table.rs`, `composition.rs` (`adduct_atoms`), `docs/agenti/xic-discard.md`.

**Done means.** ≥ 30 new cases (invented compounds), parity site/app/CLI, docs with the grammar.

**Out of scope.** Removing the duplicate readers elsewhere in the engine (FORMULA-READERS-ONE).

**Follow-ups.** Closing step of the brief.
