Read docs/coda/BRIEF.md.

# WATERS-IDX-AMBIGUOUS: Waters: an unknown mark never drops a whole function

**Goal.** When the size of a Waters `_FUNCnnn.IDX` fits both row variants, the reader picks the variant whose offsets fit the `.DAT`, not the one the mark byte suggests.

**Why.** With a row count that is a multiple of 15 and a mark byte the reader does not know, the whole function reads as 0 scans, while the doc promises "read with a notice".

**Read first.** `docs/agenti/waters.md` (line 22, marks); `crates/mzlab-lettori/src/waters/idx.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding.
- `crates/mzlab-lettori/src/waters/idx.rs:31-45` (`variant_a`): in the `(true, true)` case one row with a mark outside `MARKS` makes the file variant B, and its rows then make no sense.
- Reproduced (release CLI): a `tools/waters_sintetico.py` folder with the mark byte of every row of `_FUNC001.IDX` patched to 0x1C: with 14 rows `scans: 14`, with 15 rows `scans: 0`.

**Done means.** 1. In the ambiguous case the variant is chosen by the offsets (never going back, inside the `.DAT`, record sizes that fit); an unknown mark stays a notice (`mark_notes`). 2. A test that fails today: the 15-row folder with the unknown mark reads 15 scans with the notice; the existing tests of both variants stay green, and a 30-row file of each real variant still reads as itself. 3. Parity: same mzML SHA-256 from the `lettori-waters` module and the CLI (`tests/test_lettori_parita.py`). 4. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (`lettori-waters`: 383,072 of 385,024 B, 1,952 B of room.)

**Out of scope.** The panic at `chroms.rs:85` (READER-CRAFTED-INPUT); the full check pass of `ready()` (documented in `waters.md`).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
