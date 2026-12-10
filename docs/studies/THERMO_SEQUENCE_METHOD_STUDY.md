# Thermo sequence (`.sld`) and method (`.meth`) files: feasibility (9 Dec 2026)

Question: can mzLab open the Xcalibur sequence file and the instrument method file, and show them readably (samples, vials, volumes, paths, MS and LC settings), in the site, the app and the CLI?

Sources: only public files and documents. Nothing was decompiled and no encryption was bypassed. The reference is the MIT-licensed project `princelab/xcalibur-sld` (its README cites the public `unfinnigan` notes on the sequence row) and its six small test sequences (3-5 KB, versions 63 and 64), read here only to learn the layout. They are not copied into this repository.

## Findings

### `.sld` (sequence): feasible, small
- The file is NOT an OLE container. It is the same binary family as a `.raw`: magic `01 A1`, the UTF-16 signature `Finnigan`, a version u32 at offset 36 (63 and 64 in the six files), two 112-byte audit tags and a 1028-byte UTF-16 tag, 1356 bytes in all. `opentfraw` (`header.rs`, `audit_tag.rs`) already reads this block.
- After the header comes the table description: the header strings of the table (study, client, laboratory, company, phone, plate type, here "48 Well Plate") and a few numbers, then one record per row.
- Each record holds the same fields as the `SeqRow` that every `.raw` embeds (`vendor/opentfraw/src/seq_row.rs`): five f64 in the order injection volume, weight, volume, ISTD amount, dilution (in the test files 9.0, 0, 0, 0, 1.0), then length-prefixed UTF-16 strings: a sample type or id (`std`), empty strings, the instrument method path, the processing method, the raw file name, the data folder, and the vial (`2B05`). Rows are not equal in size: they follow the string lengths.
- NOT settled: the exact fixed head of a record (the three u32 before the vial, and the 8 bytes after the dilution), the table preamble, and which of the empty strings are id, comment and the five user labels. The owner's three real sequences (version 66, private library) are the same family, so the public layout notes hold for v66 too; the open bytes are to be pinned on them in SLD-READ-CORE; a parser must stop with a clear "not decoded" note, never guess.
- The `.raw` already shows this row through the Method window (`method_raw.rs`: vial, volume, id, comment, method name). So reading an `.sld` is a new entry to an existing document, not a new display.

### `.meth` (method): feasible through code that already exists
- The method embedded in every `.raw` is an OLE2 compound document (`method_raw/ole_raw.rs`, `ole.rs`; streams `LCQ Header`, `AuditData`, and per device `Text`, `Data`, `Header`, `Comments`) and is already turned into `method/1` (MS scan events, Orbitrap settings, TSQ transitions, LC gradient, autosampler, detectors; `docs/agenti/method.md`).
- A standalone `.meth` is expected to be the same container (the `.raw` carries a copy of it), so the plan is to feed the file to the same decoder. MEASURED on the owner's two real methods (private library, an Orbitrap Fusion and an Exploris 120): both are OLE2 containers with the same streams as the embedded method (`AuditData`, `LCQ Header`, and `Text`, `Data`, `Header` per device). No public `.meth` exists (GitHub code search finds none; PRIDE and Zenodo hold `.raw` files, not methods). One public TSQ file names its method (`...peTrpL_final_heavy-light_100min.meth`) but does not ship it.
- Older instruments (LCQ, early LTQ) store the method differently and may fall back to the text scan already used for a `.raw` without a container.

## Plan (queue rows)
1. `SLD-READ-CORE`: Rust reader for the sequence file, document `sequence/1`, synthetic fixtures, unknown parts reported.
2. `SLD-SURFACES`: site (`.wasm` + OPFS), app and CLI (`file sequence`, `--json`), byte-for-byte parity, agent catalogs. Needs 1.
3. `METH-OPEN-FILE`: open a `.meth` through the `.raw` method decoder, same three surfaces.

## Test files
In the private library (`tools/library.py fetch ID`): three `.sld` (Fusion x2, Exploris 120; ids 6226ec735c3ce38e, cbda2a7539213147, 7b66ca3b8649a7da) and two `.meth` (Fusion c9825304f7f7620a, Exploris 120 stepped e77df4128dfcedc0). They hold lab paths and sample names: local use only, nothing from them in this repository.
