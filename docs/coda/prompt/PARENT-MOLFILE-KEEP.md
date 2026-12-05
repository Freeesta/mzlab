Read docs/coda/BRIEF.md.

# PARENT-MOLFILE-KEEP: A card made from a structure file keeps its molfile notes when the ion or the time changes

**Goal.** A Flow parent card made from a `.mol`/`.sdf` file keeps only `input.spec: "molfile"`, so changing the ion, the retention time or the reference MS2 rebuilds the card from its SMILES: the `molfile_version` choice, the title and the `records` warning are lost. Let the engine take a stored `parent/1` plus the new settings and keep its source notes, the same in the site, the app and `mzlab-cli mol parent`.

**Read first.** `docs/agenti/parent-card.md`, `flow/lazy/flow-parent-card.js` (`controls`, `again`), `crates/mzlab-feat/src/chem/parent_card.rs`.

**Done means.** One Rust function (request form or a new key, most conservative choice stated in the PR), the parentcard `.wasm`, the app route and the CLI with a byte-for-byte parity test; `tests/dati/parent_card.json` and `parent_file.json` bytes unchanged; the e2e step of `tests_e2e/e2e_flow_parent_card.py` checks the warning survives an ion change.

**Out of scope.** Storing the whole molfile in the card.

**Follow-ups.** Closing step of the brief.
