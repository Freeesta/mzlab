Read docs/coda/BRIEF.md.

# USAGE-STATS: Anonymous usage timings, only after the user says yes

**Goal.** Site and desktop app send, only after an explicit yes, small batches of events (what was done, how long it took, which error key) so the owner sees where users wait and repeat actions. Design, event list and legal reading: `docs/studies/USAGE_STATS_STUDY.md` (read it whole first).

**Why.** Lab measurements use synthetic files on our machines; nobody knows where real users lose time.

**Read first.** The study above; `docs/users/privacy.md`; `mzlab/web/bug-report-testo.js` and `tools/feedback-worker/` (the report form: one host in `connect-src`, `FEEDBACK_URL`, `tools/csp_hash.py`); `mzlab/web/diagnosi.js` (the loading trace to reuse); `mzlab/web/commands.js` (command ids).

**Build.**
1. Schema `docs/schemi/usage-1.json` (closed: event kinds `open`, `step`, `wait`, `repeat`, `session`; only enums and buckets, no free string). Generated with its tool if the repo has one for schemas.
2. Lazy module `mzlab/web/uso.js` (at most ~3 KB): loaded only when the switch is on; collects from the existing trace and command dispatch, buckets sizes and durations, keeps the session id in memory only, sends one batch every 5 minutes and on `visibilitychange` hidden (`navigator.sendBeacon`). Nothing is written to storage except the user's own yes/no setting.
3. Worker `tools/usage-worker/worker.js` (`mzlab-usage`): origin check as the form, validates against `usage/1`, drops anything else, never reads or logs the IP, writes Analytics Engine data points (binding `USAGE`). README with the owner's `wrangler` steps.
4. Consent: off by default; one card asked once after the first file finishes loading ("Help make mzLab faster: send anonymous timings?" Yes / No); a switch in Settings with «What is sent» showing the last batch exactly; same in the app window. All texts through `lang/en` keys.
5. `connect-src` of `index.html` and `tauri.conf.json` gets the one host (`tools/csp_hash.py`).
6. `docs/users/privacy.md`: what is sent, off until yes, where (Cloudflare), kept three months, how to stop.

**Tests.** A pytest that runs `uso.js` under node on a scripted session and checks every batch against `usage-1.json`, plus a deny test: a payload built while a file named with a fake compound and m/z is open contains none of those strings. An e2e: no request to the host before the yes; one batch after; none after switching off. Parity: the app uses the same module; the CLI never sends (state this limit in the PR body).

**Done means.** Switch off = zero requests (tested); switch on = batches valid against the schema; privacy page updated; Worker code and owner steps ready.

**Out of scope.** The weekly report (`USAGE-REPORT`).

**Follow-ups.** Closing step of the brief.
