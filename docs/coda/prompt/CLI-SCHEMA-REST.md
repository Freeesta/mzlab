Read docs/coda/BRIEF.md.

# CLI-SCHEMA-REST: the last three JSON answers without a `schema` key

**Goal.** `ion formula --json`, `dad delay --json` and `peak table --auto` print no `schema` key (the three entries of `WITHOUT` in `crates/mzlab-cli/src/contract_schema_tests.rs`). Give each a name (`composition/1`, `dad-delay/1`, `peak-windows/1`), add the key, add a schema in `docs/schemi/`, and empty `WITHOUT`.

**Why.** The first two answers are the bytes of routes shared with the site and, for the composition, of a Python reference (`tools/composition_route_reference.py`) whose golden `tests/golden/ref/composizione*.json` compares keys one by one; the third is the object `peak table --windows` reads back. A key added in the CLI alone breaks the byte parity of CLI and site (`tests/test_composition_prep_wasm.py`).

**Read first.** `crates/mzlab-core/src/composition.rs`, `crates/mzlab-core/src/comproute.rs`, `crates/mzlab-core/tests/composition_route_parity.rs`, `tools/composition_route_reference.py`, `crates/mzlab-cli/src/dad_msat.rs`, `docs/agenti/cli-agenti.md`.

**Done means.** the three answers carry `schema` first; reference, goldens (regenerated with their tool), site consumers and the CLI give the same bytes; `peak table --windows` accepts the object with and without the key; `WITHOUT` is empty. `python3 tools/pre_pr.py` green.

**Out of scope.** Any other key or field.

**Follow-ups.** Closing step of the brief.
