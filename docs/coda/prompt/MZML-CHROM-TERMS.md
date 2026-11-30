Read docs/coda/BRIEF.md.

# MZML-CHROM-TERMS: Chromatogram arrays of an mzML read with their real terms and time unit

**Goal.** A chromatogram of an mzML is decoded with the terms its `binaryDataArray` really carries, as the spectrum path already does: terms that come from a `referenceableParamGroupRef`, single-quoted attributes, and the time unit (second, minute, millisecond, hour).

**Why.** Today such a file gives wrong times and intensities at exit 0. For an MRM run the chromatograms are the whole data.

**Read first.** `docs/agenti/readers-open.md`; `crates/mzlab-core/src/mzmlhead.rs`, `mzmlhead/reading.rs`; the spectrum path that is right: `crates/mzlab-core/src/mzml/build.rs:66-76` (`spechead`, `RtUnit`).

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `mzmlhead.rs:573-591` (`decode_with`) and `:93` (`has_accession`) search the raw text for `accession="..."`: a param group is never expanded and a single-quoted attribute never matches, so the array is read as 64-bit float without zlib.
- `mzmlhead/reading.rs:130,156` know only "second"; every other unit is taken as minutes; `:160` cuts unequal arrays silently.
- Reproduced (release CLI, hand-written mzML with one six-point SRM chromatogram, 32-bit float + zlib): terms inline: `mzlab-cli trace chrom F --id 'srm:300.1>150.2@20' --format csv` gives 0.1..0.6 min, 1..900. Same terms in a param group: exit 0, times and intensities around 1e125..1e300, and `file channels` lists the same garbage RT range. Single-quoted attributes: the SRM is listed as `an:0`/`an:1`. Time in milliseconds: rt 6000..36000; in hours: 0.0017..0.01.

**Done means.** 1. Tests that fail today: the param-group twin, the single-quote twin, the millisecond twin and the hour twin each give the same points and channel ids as the inline minute file; a missing precision term is refused with the key the spectrum path uses (`err.file.mzmlPrecision`), never guessed; unequal arrays are refused or counted (say which in the PR). 2. One shared routine with the spectrum path, so site, app and CLI get it together; add one twin to a wasm = CLI channel test (`tests/test_canali_wasm.py`), failing not skipping in CI. 3. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`motore`: 2,400,225 of 2,450,000 B.)

**Out of scope.** Numpress fragments (NUMPRESS-PARAM-GROUPS); the `<spectrum` tag walk (MZML-TAG-WHITESPACE).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
