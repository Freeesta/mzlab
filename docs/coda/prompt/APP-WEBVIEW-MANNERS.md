Read docs/coda/BRIEF.md.

# APP-WEBVIEW-MANNERS: no browser showing through the app

**Goal.** Nothing in the app window reveals that it is a web page: no browser context menu, no reload or find keys, no page zoom by pinch, no dragging of images and links as ghosts, no text cursor and selection on labels and buttons. Text fields keep cut, copy, paste and their own menu; results (tables, values) stay selectable.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). HIG Windows: custom UI that does not match the system "can make your app feel broken". The shim (`crates/mzlab-desktop/shim/desktop-shim.js`) handles drops and the title bar only; a reload in the same run is harmless but shows a blank page, and WebView2 offers Back, Refresh, Save as and Print on a right click.

**Read first.** `desktop-shim.js`, `mzlab/web/eventi.js` and `azioni.js` (the app's own right-click menus and keys, which must keep winning), `app.css` (`user-select`, `overscroll-behavior`), `startup.rs`, PR 4357 (native zoom items) if merged, `tests/e2e_window.py`.

**Scope.**
- First list what each webview does today (Linux in `e2e_window.py`; macOS and Windows from the docs, marked untried): right click on empty space, on a chart, on a text field; F5, Ctrl/Cmd+R, Ctrl/Cmd+F, Ctrl/Cmd+P, Ctrl/Cmd+U, F12, Backspace, Alt+Left, Ctrl+wheel and pinch, dragging an image or a link, swipe back.
- App only (shim plus one CSS block in `desktop-titlebar.css`): the default context menu is suppressed except in editable fields and on selected text (Copy); browser-only keys do nothing unless the page binds them; pinch and Ctrl+wheel never zoom the page (charts keep their own wheel zoom; the zoom of PR 4357 or of the text-size setting stays the one way); images, icons and links are not draggable; chrome is `user-select: none`, results stay selectable; the cursor on buttons is the arrow, as on the desktop.
- Printing: check that the report's Print works in each webview; if one cannot print, the button offers "Save as PDF/HTML" there and says why.
- Developer tools stay available in debug builds.

**Done means.** `e2e_shim.py` (Chromium, fake Tauri) asserts each rule; one `e2e_window.py` step on the real Linux window (context menu suppressed, F5 leaves the page state). The table of the first step in the PR body. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** The site (a browser must stay a browser); new menus.

**Follow-ups.** Closing step of the brief.
