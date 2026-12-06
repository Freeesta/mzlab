Read docs/coda/BRIEF.md.

# CARD-UV-CLI: The UV-Vis slot of `table card` from the CLI

**Goal.** `mzlab-cli table card T.mzfeat --id N --uv uv.json` puts the `feature-uv/1` answer of `mzlab-cli table uv` in the UV-Vis section of the card, the same bytes as the site (Card after Show in the UV-Vis slot) and the app (`feat/table` `card` with `uv`).

**Why.** FEATURE-CARD-UV gave the engine (`mzlab_feat::card::page`, argument `uv`; `card/uv.rs`), the site (`card_page` of the `.wasm` `msnfigura`) and the app (`core::card_html`, `uv`) the UV-Vis section, but no CLI flag: the compact `commands --json` had about 1,200 B left, kept for RAW-LOG-CLI. A function without a CLI route is incomplete.

**Read first.** `crates/mzlab-cli/src/table_card_cmd.rs` (HELP, ENTRY, `answer`: the `""` passed as `uv`), `crates/mzlab-cli/src/catalog.rs` (`FLAG_HELP`: add `--uv`), `docs/agenti/mzfeat-table.md` (Card), `tests/test_feat_slots_wasm.py` (`UV_ANSWER`, the card test).

**Done means.** 1. `--uv FILE` read like `--links` (missing file exit 4); a `feature-uv/1` of another row or not one is `err.card.uv`, mapped to exit 3 in `exit.rs` with a hint in `error_text.rs`. 2. The CLI leg joins the UV part of the card test in `tests/test_feat_slots_wasm.py`, byte for byte, and `table_card_cmd_tests.rs` pins the exit codes. 3. A help example chains `table uv --out uv.json` and `table card --uv uv.json`; `commands --find "uv card"` reaches it. 4. Guards not raised: compact `commands --json` < 34,000 B; if there is no room, trim per `docs/agenti/cli-catalog.md`, never by shortening summaries.

**Out of scope.** `--pda/--blank/--delay` on `table card` (one way in: the answer of `table uv`).

**Follow-ups.** Closing step of the brief.
