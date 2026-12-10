Read docs/coda/BRIEF.md.

# METH-OPEN-FILE: open a Thermo instrument method (`.meth`) on its own

**Goal.** A standalone `.meth` shows the same `method/1` document as the method embedded in a `.raw`: MS scan events and settings, TSQ transitions, LC gradient and autosampler, detectors, lock masses. Study: `docs/studies/THERMO_SEQUENCE_METHOD_STUDY.md`.

**Read first.** The study; `docs/agenti/method.md` (section "Embedded method", `method_raw/ole_raw.rs`, `ole.rs`); the Method window code named there.

**Do.**
- The `.meth` is an OLE2 container with the same streams as the embedded one (checked on two real files: `AuditData`, `LCQ Header`, `Text`/`Data`/`Header` per device). Real files: library ids c9825304f7f7620a (Fusion) and e77df4128dfcedc0 (Exploris 120, stepped), `python3 tools/library.py fetch ID`. Open each with the `.raw` decoders and compare with the method inside a `.raw` of the same instrument; report any difference.
- Reuse the `.raw` decoders on the container; add only what differs. A container that is not found, or an older format, gives the existing `meta.notDecoded` warning, never a guess.
- Surfaces: site (`.wasm` + OPFS), app and CLI (`file method` accepts `.meth`, `--json`), byte-for-byte parity, catalogs, discoverability, as in the brief. Fixtures: build a synthetic container from the streams of the synthetic `.raw` writer; no real method text, names or paths in the repository.
- Add a test that extracts the container embedded in a library `.raw` and opens it as a `.meth`: same document as the `.raw` method (skips without `MZLAB_DATI` locally; in CI use the synthetic one).

**Done means.** A real `.meth` of each family opens locally with the same document as its `.raw`; the three surfaces agree on the synthetic file; `pre_pr.py` green.

**Out of scope.** Sequences (`.sld`); writing a `.meth`; editing methods.

**Follow-ups.** Closing step of the brief.
