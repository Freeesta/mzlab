Read docs/coda/BRIEF.md.

# APP-LINKS-MAC-WIN-CHECK: outside links in the real macOS and Windows windows

**Goal.** Proof that in the macOS and Windows app a `target="_blank"` link, a `window.open` and a plain outside link reach the system opener and the window stays on the app, as on Linux.

**Why.** APP-EXTERNAL-LINKS (`crates/mzlab-desktop/src/links.rs`, `docs/agenti/rust-desktop-window.md`) was tried only in the Linux window (`tests/e2e_window.py` `check_links`). No WebDriver reaches the WKWebView of macOS; `tests/e2e_smoke.py` runs the real window on every system through the app's own probe (`smoke.rs`).

**Scope.**
- Extend the smoke probe: with `MZLAB_OPEN_LOG` set, the page clicks the three kinds of link and the report says which URLs reached the log and whether the page is still the app. A scripted click may be a blocked pop-up in a webview: say per system what the probe can and cannot prove, and for what it cannot, write the two-line hand check (click "Report a problem" in the app: the browser opens).
- If a system drops the request before the handler, fix it in `links.rs` / `startup.rs` (for example a click interception in the shim that calls a command using the same `decide` rule) and keep one rule.

**Read first.** `links.rs`, `startup.rs` (`base_window`), `smoke.rs` and `tests/e2e_smoke.py` (how the probe drives the page without WebDriver), `e2e_window.py` `check_links`, `.github/workflows/desktop.yml`.

**Done means.** `e2e_smoke.py` asserts the links part on macOS and Windows runners where it can; the hand check is in `docs/agenti/rust-desktop-window.md`. `python3 tools/pre_pr.py` green.

**Out of scope.** Linux; new links; an opener plugin.

**Follow-ups.** Closing step of the brief.
