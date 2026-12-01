# Format facts of real lab files (`tools/format_facts.py`)

Dev-only helper for the owner: it reports FORMAT FACTS and COUNTS of real files so that tasks blocked on facts (`RAW-VERSIONS`, `FILE-METHOD-FIELDS`, `ION-COUNTS-LABELS`, `BIOTRANSFORMER-FORMAT`) can go on, without a name, path or data value reaching this public repo. Python stdlib only, no product logic.

## Run it
On your own computer, in a clone of this repo:

    python3 tools/format_facts.py /path/to/folder-or-file [more paths]

It walks folders. Paste the printed text to the coordinator; read it first. Exit codes: 0 report, 2 usage or nothing found, 3 refused (nothing printed).

## What it prints
- Counts of files by kind (`.raw`, `.wiff`, `.wiff2`, delimited text, other, vendor `.raw` directories).
- Thermo `.raw`: the file version number (u32 after the 36-byte header start), counted.
- Sciex `.wiff`: samples per file, experiments per method, scan type code histogram (u32 at +122 of `ExperimentHeader`), the shape of every stream under an experiment (digits as `#`, count, distinct byte sizes), and per scan type code the parameter ids (`DP`, `CE`, ...) found in `MassRangeEx` / `ParameterData` streams: the candidates for fill time and Q1 resolution. `.wiff2`: only the container kind.
- A BioTransformer-like CSV (header holds `SMILES` and a formula, mass, reaction, metabolite or precursor column): the header's column names, the delimiter, quoting, BOM and line ending. No row.

## Redaction by construction
Nothing is copied from a file but values that pass a whitelist: stream and storage names of a fixed shape (else `<other>`), parameter ids and CSV column names only from fixed vocabularies in the tool (anything else is counted as `<other>`, never printed: a method stream or header can hold a compound or sample name), integers. File and folder names, sample names, vials, operators, log text and numbers of the data are never read into the report. As a last guard the run is refused (exit 3) if the text contains a file or folder name of the input of four or more characters.

Tests: `tests/test_format_facts.py` (synthetic files only, written with `tools/cfb_write.py`).
