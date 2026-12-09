Read docs/coda/BRIEF.md.

# ENGINE-READERS-STUDY: What the engine would weigh without the `.wiff` and Agilent `.D` readers

**Goal.** The first visit of the site is bound by the engine download (1,093 KB of gzip). The build flags are exhausted (`docs/agenti/site-speed-roadmap.md`, lever 1); only less code makes it smaller. The engine opens `.wiff` and Agilent `.D` by itself, and those readers with their method code are about 16 % of its code (name section before `wasm-opt`: `agilent`, `wiff`, `methodinfo`, `method_wiff`, `methodview`, `chromeleon`, `ole`). A `.raw` is already read through its module (`external.rs`). Study, with numbers, what moving the two readers behind the `sciex` and `agilent` modules would give and cost. Study only: no product change.

**Read first.** `docs/agenti/readers-module.md`, `docs/agenti/wasm-caps.md`, `docs/agenti/site-speed-roadmap.md`, `external.rs` (new, in `crates/mzlab-core/src/`), `crates/mzlab-wasm/`, `tools/twiggy_wasm.sh`.

**Done means.** (1) A build of the engine with the two readers cut out behind a throw-away feature (not merged), through `tools/wasm_opt.sh`: bytes and gzip before and after. (2) What a `.wiff` and a `.D` user then download at the first file, and the time to the first chart both ways (`tests_e2e/misura_caricamento.py`, synthetic files). (3) Every route that today needs the engine's own reader (DAD, method, samples, "Download .mzML") and what it would need from the module. (4) First visit before and after with `tests_e2e/misura_h2.py --kbps 20000`. (5) A section in `docs/agenti/site-speed-roadmap.md` with the numbers and a recommendation; if it pays, one queue row for the move with `needs owner decision`.

**Out of scope.** Merging the move itself; any cap change.

**Follow-ups.** Closing step of the brief.
