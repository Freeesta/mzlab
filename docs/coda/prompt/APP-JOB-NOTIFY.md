Read docs/coda/BRIEF.md.

# APP-JOB-NOTIFY: a system notification when a long job ends in the background

**Goal.** If the owner said yes (row note): when a job longer than a minute ends while the app is not in front, one system notification says what ended ("Feature table ready: 12 files" / "Conversion failed: 1 of 20"); a click brings the window forward on that result.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). The icon sign of APP-JOB-DONE-SIGNAL is easy to miss on a second screen. HIG Notifications: consent first, one per event, concise, no sensitive content, nothing when the app is in front. It costs a permission prompt on macOS and a new plugin, which is why the owner decides.

**Read first.** APP-JOB-DONE-SIGNAL (its aggregator and rule are reused: this row only adds the banner), `crates/mzlab-desktop/src/busy.rs`, `capabilities/default.json`, `tauri-plugin-notification` for the pinned Tauri version (weight from `cargo tree`), `docs/agenti/rust-desktop.md`.

**Scope.**
- Permission is asked the first time a job passes one minute with the app in the background, never at first start. Denied = never asked again; the icon sign stays.
- Text through `lang/` keys; file names are not shown (a count and the kind of job only), so nothing private appears on a shared screen.
- One notification per batch; old ones are removed when the app comes to the front.
- A setting only if the platform offers no per-app switch; macOS and Windows both have one, so none is planned.
- Unsigned builds: check that notifications work at all on macOS before the app is signed; if not, the row waits for APP-SIGN-NOTARISE and the PR says so.

**Done means.** Unit tests of the rule (front, short, batch, denied) with a fake notifier; hand-check lines per system. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** Actions inside the notification; sounds; notifications for updates.

**Follow-ups.** Closing step of the brief.
