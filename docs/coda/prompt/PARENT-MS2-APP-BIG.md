Read docs/coda/BRIEF.md.

# PARENT-MS2-APP-BIG: The app reads a large reference MS2 of the parent card from disk

**Goal.** In the desktop app, the Flow parent card checks a reference MS2 file of any size: the native engine reads the file from disk in blocks (as `mzlab-cli mol parent-ms2`), instead of the page sending its bytes as base64.

**Why.** Follow-up of PARENT-MS2-SCAN. The app route `feat/grafo` kind `parentms2` takes `{"data": base64, ...}` because the page has no binary request (as `open/1`), so the card leaves files over 256 MB to the CLI. The site already reads any size in blocks through its engine worker.

**Read first.** `docs/agenti/parent-card.md` (section "Reference MS2 check"), `crates/mzlab-desktop/src/feat_graph.rs`, `crates/mzlab-desktop/src/engine.rs` (`pick`, the files of the disk by number), `mzlab/web/disegno-verifica.js` (`parentMs2`).

**Done means.** A file the app knows by number (or a native file dialog) is read with `mzlab_core::parentms2::check` over the file on disk; the same `parentms2/1` bytes as the CLI and the site (desktop test against the function); the 256 MB note of the card goes away in the app. No existing output byte changes. Synthetic data only.

**Out of scope.** Nothing else; but a vendor file (`.raw`, `.wiff` + `.wiff.scan`, `.D`) goes the same way: today its members cross as base64 (`members`, `parentms2_set::check_set_json`); read them from disk with `check_set` and `mzlab_lettori::open_sample`.

**Follow-ups.** Closing step of the brief: delete your row and this file; delete your id from the `needs first` cells; name each concrete follow-up in the PR body and add its row and prompt.
