Read docs/coda/BRIEF.md.

# LIB-WASM-UNDER-CAP: libraries .wasm back under 614,400 B (not before 14 Dec)

**Goal.** The libraries module (`crates/mzlab-lib-wasm`, cap 614,400 B in `tools/moduli/librerie.toml`) is 616,980 B on main since #4535, +46,781 B over the run before. Bring it back under the cap. Measure first what #4535 pulled in (`twiggy top` or `cargo bloat` on the wasm32 release build; `tools/cargo_wasm.sh`, `wasm-bindgen --target web` 0.2.129, `tools/wasm_opt.sh FILE 99999999 libraries @motore`). Most prudent first: move the comparison table export to the module that already formats tables; share the existing formatter; only then propose a cap step in `docs/agenti/wasm-caps-log.md`.

**Read first.** `docs/agenti/wasm-caps-log.md`, `tools/moduli/librerie.toml`, `tools/moduli.py`.

**Done means.** CI line `libraries .wasm (optimised)` under 614,400 B without the warning; `tools/moduli.py --measure` rewrote `misura`; bytes of every output unchanged (isotope table and libraries parity tests).

**Out of scope.** New features.

**Follow-ups.** Closing step of the brief.
