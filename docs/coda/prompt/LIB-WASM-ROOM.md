Read docs/coda/BRIEF.md.

# LIB-WASM-ROOM

**Goal.** The optimised `librerie` module is 614,082 B against a cap of 614,400 B. Build it with `tools/cargo_wasm.sh`, run `twiggy top` on the wasm-bindgen output and list what `iso_fit` links (about 40 KB: `isofit::fit`, the answer writer, `ionpattern::add_formula`, the adduct table, `isoscore`). Slim without changing a byte of any answer (the parity tests and `isofit_tests.rs` are the guard), or propose a module of its own for `iso_fit` to the owner (`wasm-moduli.md` rule: a new module needs the owner's yes). Never raise the cap.

**Read first.** `docs/agenti/wasm-caps.md`, `tools/moduli/librerie.toml`.

**Done means.** The module has at least 10 KB of room, with the before/after sizes in the PR body.

**Out of scope.** Anything not named in the goal.

**Follow-ups.** Closing step of the brief.
