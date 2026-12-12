Read docs/coda/BRIEF.md.

# READ-REPORT-ONE: one read report, the same in site, app and CLI, with "Donate this file"

**Goal.** Owner's request (11 Dec 2026): when part of a file is not readable (a new instrument, a new format version, a new source, unknown blocks), mzLab shows everything it understood and says clearly what is missing. Today each reader says it its own way: `Losses` (counts and one cause key, exit 3), `meta.notDecoded` notes (Agilent, Bruker, Shimadzu, Waters), `not_carried` (a fixed list per reader in `conversion/1`), `method/1.warnings`, Thermo `Warning::Skipped`. `file info --json` shows none of the losses (READ-PARTIAL-ALL notes). Join them in one report.

**Read first.** `docs/studies/TOLERANT_READERS_STUDY.md` (the proposed shape), `crates/mzlab-core/src/readers/outcome.rs`, `crates/mzlab-cli/src/convert_report.rs`, `docs/agenti/cli-agenti.md`, the donation link of PR #4666 (memory note: community files, link "Donate this file"), the owner's UI rules (short label, detail in the tooltip, fewer borders).

**Do.**
1. A `read-report/1` object built in the engine for every open: `read_percent` (items read of items declared, spectra and traces counted apart), `version` (`found`, `read_as`, `verified`), `parts` (one entry per structure: `read`, `skipped`, `not_decoded`, `assumed`, with a short English detail and a `lang/` key), `losses` (today's counts and causes). The existing notes become entries; no information is dropped.
2. Shown in: `file info --json` and `file convert --json` (stable keys, schema file, exit 3 unchanged for losses), the CLI stderr (one line per part, as today's `note:` lines), the site and app on open (a short chip "Read 97%" or "Read in part" next to the file; the tooltip lists the parts; the full list in the file's info panel), and the written mzML (one userParam with the percent and the parts).
3. When the report has a guessed version or an undecoded part, the chip's tooltip and the info panel carry the "Donate this file" link with the reason prefilled (format, version, part), so the file that would teach mzLab the new layout reaches the library.
4. Parity test: the same report JSON from the wasm session, the app and the CLI for a synthetic file with one undecoded part and one lost scan. Catalog entries for agents; `commands --find "partial read"` reaches it.

**Done means.** A library file with an undecoded part opens in site and app with the chip and the link, and the CLI JSON has the same report. `python3 tools/pre_pr.py` green; `.wasm` sizes in the PR body.

**Out of scope.** New decoding. The donation form itself.

**Follow-ups.** Closing step of the brief.
