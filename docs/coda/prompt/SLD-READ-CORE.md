Read docs/coda/BRIEF.md.

# SLD-READ-CORE: read the Thermo Xcalibur sequence file (`.sld`)

**Goal.** Open an `.sld` and give its table as a document `sequence/1`: header (version, audit tags, table strings such as plate type), and one entry per row (row number, vial, injection volume, sample weight, sample volume, ISTD amount, dilution, sample id and comment if present, instrument method path, processing method, raw file name, data folder). Study: `docs/studies/THERMO_SEQUENCE_METHOD_STUDY.md`.

**Read first.** The study; `vendor/opentfraw/src/seq_row.rs`, `header.rs`, `audit_tag.rs`; `docs/agenti/method.md` (how the `.raw` sequence row is shown, "unknown value is absent").

**Do.**
- The file starts like a `.raw` (magic `01 A1`, `Finnigan`, version at offset 36, 1356-byte header). Parse the table after it from the length-prefixed UTF-16 strings and the five f64 of each record. Where a part is not decoded (record head, preamble), say it in `warnings` (`meta.notDecoded` with `place`) and keep the bytes' count and SHA-1 in `fields`; never guess. Truncated or odd files must give a clear error (`err.*` with a context line), never a panic.
- Put the logic in Rust (a new module of `mzlab-core` or `mzlab-lettori`, files under 500 lines, no new heavy dependency). Do not extend the `opentfraw` trait; use the existing header reader.
- Fixtures are SYNTHETIC: a writer in the tests builds an `.sld` byte by byte from the layout (as `crates/mzlab-lettori/tests/common/thermo.rs` does for `.raw`). Do not copy any real sequence into the repository. The owner's three real `.sld` (version 66; library ids 6226ec735c3ce38e, cbda2a7539213147, 7b66ca3b8649a7da, `python3 tools/library.py fetch ID`) are for pinning the open bytes; use them locally only, with a test that skips without `MZLAB_DATI`.
- Write the layout, the open points and the document keys in a new area file under `docs/agenti/` and one row in `INDICE.md`.

**Done means.** `sequence/1` schema (generated), unit tests on synthetic files of versions 63 and 64, a fuzz-style test on truncated bytes, `python3 tools/pre_pr.py` green.

**Out of scope.** Site, app and CLI surfaces (SLD-SURFACES); writing an `.sld`.

**Follow-ups.** SLD-SURFACES. Closing step of the brief.
