Read docs/coda/BRIEF.md.

# AUDIT-B: Audit readers, wasm, CLI and app for bugs and bottlenecks

**Goal.** Find the real bugs, performance bottlenecks and parity gaps of the file readers, the wasm modules, `mzlab-cli` and `mzlab-desktop`, and turn each group into a ready CODA row plus a DEV prompt. You write findings and prompts only; you edit no product code.

**Why.** Every file enters through a reader: a misread scan is wrong data everywhere. The browser has a hard memory ceiling, and site, app and CLI must give the same bytes.

**Read first.** `docs/coda/AUDIT.md` (method, evidence, output format, stopping rule: follow it exactly). Then `grep -n 'reader\|mzidx\|memory\|wasm\|parity\|cli\|native' docs/agenti/INDICE.md` and only the matching area files (`extending.md`, `memory.md`, `memory-limits.md`, `wasm-caps.md`, `parity.md`, `cli-agenti.md`, `measurements-speed-raw.md`); `docs/agenti/optimizations-tried.md`.

**Scope.** `crates/mzlab-lettori` (mzML/numpress/mzXML, Thermo `.raw`, SCIEX `.wiff`, Agilent/Bruker `.D`, ANDI), the readers in `crates/mzlab-core` (agilent, `.mzidx` write and read), converters (`file convert`, mzML writer), every `crates/*-wasm` and `tools/moduli/*.toml`, `crates/mzlab-cli`, `crates/mzlab-desktop`.
Hot spots to check one by one: whole-file reads or double buffers where a reader could stream; offsets and lengths as `u32`/`usize` casts on files over 4 GB; `unwrap` on malformed or truncated input (compare with the fuzz targets); base64/zlib/numpress decode copies; `.mzidx` build time and size; wasm exports returning a whole `Vec<u8>` (rule in `memory.md`); `serde_json` of large outputs across the boundary; wasm modules near their cap and code that could move to a lazy module; CLI `--json` key stability, exit codes and stderr use; the desktop blocking its UI thread on I/O; any function on one face without the others or without a byte-for-byte parity test.
Measure on synthetic files (`tools/dati_sintetici.py`) of stated size: time, peak RSS, `.wasm` raw bytes (`twiggy` where useful).

**Done means.** One PR on `claude/audit-b` adding, per finding group ordered by severity, a CODA row and `docs/coda/prompt/<ID>.md` for a Sonnet DEV chat (one area, one goal, one PR, evidence with file:line and numbers, a test that fails before and passes after, English only, guards not raised: compact `commands --json` < 33,000 B, docs <= 25,600 B, wasm caps). PR body: every hot spot above with its finding or "checked, fine", the small-findings table, the base SHA. `python3 tools/pre_pr.py` green; report one line.

**Out of scope.** Editing product code or tests; engine algorithms, models and exports (AUDIT-A); web JS, Python, CI (AUDIT-C); launching chats or merging; new formats.

**Follow-ups.** Closing step of the brief: delete your row and this file (and `docs/coda/AUDIT.md` if no other AUDIT row remains); the new rows are the follow-ups.
