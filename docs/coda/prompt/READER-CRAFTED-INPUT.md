Read docs/coda/BRIEF.md.

# READER-CRAFTED-INPUT: Four reader panics and one hang on cut or crafted files

**Goal.** The inputs below give an `err.file.*` answer, and the mutation and fuzz seeds reach the code that held them.

**Why.** `panic = "abort"`: each is exit 7 (`err.run.internal`) in the CLI, a dead app and a trapped `.wasm` worker.

**Read first.** `docs/agenti/extending.md`, `docs/agenti/study-security.md` ("How to regenerate"); `crates/mzlab-lettori/tests/reader_mutations.rs`, `fuzz/ingressi_lettori.rs`, `fuzz/ingressi.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. All reproduced on the release CLI.
- `crates/mzlab-lettori/src/waters/chroms.rs:85`, `b[HEADER..]`: a `_CHROnnn.DAT` listed by `_CHROMS.INF` shorter than 128 B (a 60 B file; `file channels X.raw`).
- `crates/mzlab-lettori/src/bruker/sqlite_schema.rs:52`, `t[a + 1..b]`: a `PRIMARY` part whose last `)` lies before its first `(` (`file info X.d`).
- `crates/mzlab-core/src/spechead.rs:346`, `expect("in a precursor")`: an empty `<spectrum/>` inside `<precursor>` followed by `<selectedIon>` (`file index`).
- `crates/mzlab-lettori/src/open/np_rewrite.rs:42`, `s[i.saturating_sub(1)..]`: a multi-byte character right before `defaultArrayLength="` in a numpress mzML.
- Hang: `crates/mzlab-core/src/agilent_ext/scan_lc.rs:70-87`, `expand()` bounds depth, not breadth: an `MSScan.xsd` of 5 chained types of k elements: `file info` takes 0.12 s at k = 10, 3.4 s at k = 20 (4 KB), 23.8 s at k = 30 (5.9 KB).
- Seeds: `fuzz/ingressi_lettori.rs:84-86` feeds Waters only `_FUNC001.DAT` and `_HEADER.TXT` (open refuses without `_FUNCTNS.INF`); `lettori_agilent` feeds no xsd; `reader_mutations.rs` has no Agilent case and no `_CHROMS.INF`; the `wiff` target (`fuzz/ingressi.rs:83-113`) never calls `method`, `losses`, `listing` or `dad_*`.

**Done means.** 1. One unit test per input, failing today, each ending in the error key of its format; `expand` caps the flattened field count and refuses in under a second. 2. The seeds above are added so the harness reaches those paths; `MZLAB_MUTAZIONI=20 cargo test -p mzlab-lettori --features tutte --test reader_mutations` is clean. 3. Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body. (Rooms: `lettori-waters` 1,952 B, `lettori-aperti` 1,198 B.)

**Out of scope.** Wrong-data fixes of the same readers (their own rows); security item S5.

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
