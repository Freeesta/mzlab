# BioTransformer by file exchange

mzLab runs nothing of BioTransformer, bundles none of its rules or code and calls no network. The user runs the tool (its own site or its jar) on a file mzLab writes and hands the output file back. Code: `crates/mzlab-feat/src/hypo/biot.rs` (export, reader, `imported/1`), `crates/mzlab-ops/src/run/feat/run_tp.rs` (`biot_text`, `generate_text`), `crates/mzlab-cli/src/mol_biot_cmd.rs`. Licence rule: `docs/studies/TRANSFORMATION_RECORD.md`.

## Steps
1. **Input file**: `mzlab-cli mol biot SPEC [--out in.csv] [--json]` (SPEC as in `mol parent`) writes `ID,SMILES` and one line: the parent's SMILES, the ID its name or `parent`. `--json` wraps it as `biot-input/1` (`schemas`). A SMILES with a comma, quote or line break is refused (`error.biot.smiles`).
2. **Run BioTransformer** outside mzLab and export its result as CSV. The column layout is not checked against a real run: the reader is header driven (case and spaces ignored) and takes `Molecular formula`/`formula`, `Major Isotope Mass`/`monoisotopic mass`/`exact mass`, `Metabolite ID`/`id`/`name`, `SMILES`, `Precursor ID`, `Reaction`, `Enzymes`, `Biosystem`; comma or tab; quoted fields. A file with neither a formula nor a mass column is refused (`error.biot.columns`).
3. **Output file**: `mzlab-cli mol biot out.csv` prints `imported/1` (compounds with `provenance` = `BioTransformer; reaction=..; enzyme=..; biosystem=..; precursor=..`). Each row left out is listed with its line and reason (`query` = the parent itself, `formula` = unreadable formula, `no_formula_or_mass`) in `skipped`, and as `note:` lines on stderr.
4. **Hypotheses**: give `tp.generate` the CSV itself, or its `imported/1`, on the optional `imported` input (several allowed). Each compound is a hypothesis of source `imported` that keeps its provenance in the `hypotheses/3` registry; compounds on one ion join their provenances with ` | `. The registry has an `imported` block (rows read, kept, left out with line and reason) only when a list was given; without one the bytes are unchanged.

## Parity
`tests/dati/biotransformer.json` (input, list, registry sha256): CLI `crates/mzlab-cli/src/mol_biot_cmd_tests.rs`, app `crates/mzlab-desktop/tests/biot.rs` (`feat/grafo` kind `biot`), site `tests/test_biot_wasm.py` (`tp_biot`, `tp_generate` of the `hr` `.wasm`). Core: `crates/mzlab-feat/tests/biot.rs` (synthetic `tests/dati/biotransformer_output.csv`).

## Limits
`tp.link` and `tp.filter` redo the hypotheses without the imported lists, so a registry that holds imported entries is refused there (`err.flow.link.hypotheses`): the proofs do not search imported hypotheses yet.
