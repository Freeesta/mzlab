Read docs/coda/BRIEF.md.

# APP-BUSY-AWAKE: a running job is not slowed or cut when the window is hidden

**Goal.** While a conversion, an index build, a feature detection or a Flow run is running, the app keeps full speed with its window hidden or minimised and the computer does not go to idle sleep. When nothing runs, the app asks for nothing.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). Laptops sleep after minutes of no input; macOS App Nap and the webview throttle a hidden window (the page polls progress every 300 ms, `shim/desktop-worker.js`). Tauri has a `background_throttling` window option (WebKit only, macOS 14+). Nothing in the app asserts activity today (`grep -rn 'beginActivity\|SetThreadExecutionState' crates/mzlab-desktop` is empty). Not yet measured.

**Read first.** `crates/mzlab-desktop/src/busy.rs` (the jobs an update waits for), `conv_queue.rs`, `idxbuild.rs`, `flow_live.rs`, `startup.rs`, `shim/desktop-worker.js`, the measurement diary (grep `measure` in `docs/agenti/INDICE.md`).

**Scope.**
- Measure first on Linux (xvfb, window minimised) the time of a synthetic conversion with the window shown and hidden; say what cannot be measured without a Mac. If hidden costs under 3 % on every system that can be tried, keep only the sleep part.
- One guard tied to `busy.rs`: held while any job runs, dropped at the end, whichever way the job ends. macOS: `NSProcessInfo.beginActivity` (user initiated, idle system sleep disabled; never display sleep); Windows: `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)` on a thread that lives as long as the guard; Linux: the session inhibit over D-Bus only if it needs no new heavy dependency, else stated as not done.
- The page's progress must be right when the window comes back even if its timers were throttled: it asks the state once on `visibilitychange`.
- Logged in the app log when taken and released. No setting.

**Done means.** Unit test of the guard counting (nested jobs, error path) with a fake platform call; measures in the PR body; hand-check line for macOS (`pmset -g assertions` shows the assertion during a job and not after). `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** Keeping the display on; running jobs after the app is closed.

**Follow-ups.** Closing step of the brief.
