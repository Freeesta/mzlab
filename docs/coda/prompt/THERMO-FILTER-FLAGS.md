Read docs/coda/BRIEF.md.

# THERMO-FILTER-FLAGS: The Thermo scan filter keeps every flag of the instrument's own

**Goal.** The filter string mzLab rebuilds for a Thermo scan (`vendor/opentfraw/src/scan_filter.rs`) equals the one msconvert reports, flag for flag: `w` (wideband activation), `sid=<V>` (source fragmentation), `cv=<V>` (FAIMS), `lock`, `@ptr`/supplemental activations, and the detector/`t` (targeted) letters.

**Why.** The Orbitrap study (PR 4429) compared every spectrum with msconvert: on an LTQ Velos file every MS2 filter lacks `w`, on an LTQ Orbitrap XL file every filter lacks `sid=10.00`, on Eclipse and Lumos FAIMS files every filter lacks `cv=`, on the Stellar test file `sid=` and `t`. The filter is what users search and group scans by, and `file method` builds its rows from it.

**Read first.** `docs/agenti/readers-module.md`, `vendor/opentfraw/src/scan_filter.rs`, `vendor/opentfraw/src/scan_event.rs` (`read_described`: the voltages after the coefficients are the `sid=`/`cv=` values, now skipped), the trailer labels `FAIMS CV:`, `FAIMS Voltage On:`, `API Source CID Energy:`. Fixtures are public files that are not in any repository (name, source and sha256 in `~/mzlab-riferimenti/orbitrap-studio/da-portare/FIXTURES.tsv` on the owner's Mac, each with `NAME.pwiz-headers.mzML.gz`, the msconvert mzML without binary data); project memory `studio-orbitrap.md` says how to bring them into a chat.

**Done means.** 1. For each flag, where the value comes from (event preamble byte, event voltages, trailer) is found and written in the area doc. 2. The filters of the fixture files equal msconvert's on every spectrum, checked with a script kept in `tools/` that compares a converted mzML with a headers-only msconvert mzML. 3. Unit tests with invented bytes for each flag. 4. The files that already matched keep the same filters (`tools/external_reference.py`, `python3 tools/reader_coverage.py references`). 5. `file method` rows no longer split or merge precursors because of a missing flag.

**Out of scope.** Changing the number of decimals of the filter; the SRM filters.

**Follow-ups.** Closing step of the brief.
