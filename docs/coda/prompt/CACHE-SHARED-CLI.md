Read docs/coda/BRIEF.md.

# CACHE-SHARED-CLI: One index and mzML cache for the app and the CLI

**Goal.** The app keeps indexes in `app_cache_dir()/mzidx` by size and name and converted mzML in `app_cache_dir()/mzml/<hash>`; `mzlab-cli` keeps an opt-in cache (`--cache DIR`, `MZLAB_CACHE`) keyed by SHA-256, sample and index format. An agent that runs the CLI on files the user opened in the app rebuilds everything, and the reverse. Give both one layout and one key, and let the CLI find the app's folder with a flag value such as `--cache app`.

**Read first.** `docs/agenti/cli-index-cache.md`, `crates/mzlab-cli/src/idx_cache.rs`, `docs/agenti/rust-desktop.md` (index folder, conversion queue), `crates/mzlab-desktop/src/kept.rs` (indexes kept between runs, PR 4239).

**Done means.** (1) An entry written by one side is reused by the other, proved by a test in each direction. (2) A fast path that avoids hashing an unchanged file again (size, date and the `built_from` probe map to the entry). (3) `--json` output, exit codes and stdout of the CLI unchanged with and without the cache; catalog guards respected (no new command; one flag value at most). (4) The app's cap and "Clear cache" also cover what the CLI wrote there.

**Out of scope.** The site; network or shared-drive caches.

**Follow-ups.** Closing step of the brief.
