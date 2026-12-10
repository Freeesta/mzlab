Read docs/coda/BRIEF.md.

# SEC-WEB-MANIFEST-SIGN: the web-part update is signed, not only hashed

**Goal.** S3 of `docs/agenti/study-security.md`. The app updates its web part (`crates/mzlab-desktop/src/update.rs`) from `https://freeesta.github.io/mzlab/static/manifest.json`; the manifest and every SHA-256 it lists come from the same host as the files, so a compromised Pages deploy ships any web part (the file names are already checked by `safe_rel`, sizes are capped, a failed trial returns to the previous version). Sign the manifest with a key whose public half is compiled into the binary and verify it before any download. Use the minisign format the Tauri updater already uses (`tauri-plugin-updater` brings the verifier; see `docs/agenti/rust-desktop-selfupdate.md` for the key, `TAURI_SIGNING_PRIVATE_KEY`, and how `desktop.yml` injects the public key). Refuse a manifest without a valid signature with an `update.error.*` key; keep the downgrade rule (`check`).

**Read first.** `docs/agenti/rust-desktop-update.md`, `update.rs`, `update_tests.rs`, `tools/updater_manifest.py`, `.github/workflows/pages.yml`, `desktop.yml` (step "Updater key").

**Done means.** `manifest.json.sig` is written by `pages.yml` with the same secret as the installers; tests: valid signature accepted, a changed byte, a missing or foreign-key signature refused with nothing downloaded; the site keeps working without the key (the signature is only read by the app). `python3 tools/pre_pr.py` green.

**Out of scope.** Rotating the key; Windows code signing.

**Follow-ups.** Closing step of the brief.
