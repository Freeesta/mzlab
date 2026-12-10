Read docs/coda/BRIEF.md.

# SEC-CSP-BLOB: no `blob:` in `script-src` of the app window

**Goal.** The CSP of the site (`mzlab/web/index.html`) and the app (`crates/mzlab-desktop/tauri.conf.json`) allows `blob:` in `script-src`: a page-controlled `blob:` URL can run as script, the channel that turns an HTML injection into the file-reading routes of the app window. Find every `blob:` script use (workers are `worker-src`, which is separate; look for `new Worker(blobUrl)` being the only legitimate use, and for `import()` or `<script src=blob:>`), replace them with same-origin files, and drop `blob:` from `script-src` in both CSPs (`python3 tools/csp_hash.py` regenerates the hashes). Also try `style-src 'unsafe-inline'`: list what needs it and move it to classes if few.

**Read first.** `docs/agenti/study-security.md` ("Clean areas", CSP), `tools/csp_hash.py`, `tests/test_llm_csp.py`.

**Done means.** no `blob:` in either `script-src`; the e2e of the site and of the window run (workers, Draw frame, 3D view, export) show no CSP violation in the console; a test pins the two policies. `python3 tools/pre_pr.py` green.

**Out of scope.** Moving to nonces; `connect-src`.

**Follow-ups.** Closing step of the brief.
