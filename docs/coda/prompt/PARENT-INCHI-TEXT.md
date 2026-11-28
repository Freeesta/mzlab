Read docs/coda/BRIEF.md.

# PARENT-INCHI-TEXT: A pasted InChI string as the parent: parse it to a structure in Rust (today only an InChIKey lookup works; `err.mol.draw.inchi`)

**Goal.** Parse a pasted InChI string (`InChI=1S/...`) into a structure for `parent/1`, `mol draw` and the Flow parent card.

**Why.** Follow-up of the parent card (`parent/1`). `mol parent` and the Flow parent card take a SMILES, a molfile, a name or an InChIKey; a full InChI text is refused with `err.mol.draw.inchi` because mzLab has no InChI reader.

**Read first.** `docs/agenti/parent-card.md`, `crates/mzlab-feat/src/chem/parent_card.rs`, `crates/mzlab-feat/src/chem/draw.rs`, `docs/agenti/mol-draw.md`.

**Done means.** A Rust InChI reader (main layer: formula, connectivity, hydrogens, charge; the rest reported as not read) used by every route that takes a spec, with golden cases from synthetic molecules; no new dependency that needs a bundler. The function in the site (`.wasm` + OPFS), the app and the CLI with a byte-for-byte parity test (the wasm leg fails, not skips, in CI), `--json` with stable keys, a test that the entry point is found (`commands --find`). No existing output byte changes. Synthetic data only.

**Out of scope.** Stereo layers, writing InChI.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
