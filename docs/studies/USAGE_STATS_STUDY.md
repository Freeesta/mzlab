# Anonymous usage statistics: study (Dec 2026)

Question from the owner: can mzLab count, anonymously, what users do and how long each step takes, to find the bottlenecks and the actions that waste time? Short answer: yes, with an opt-in switch, a small free Cloudflare Worker and a closed list of events that never carries data. Owner, 9 Dec 2026: not now. Queue rows `USAGE-STATS` and `USAGE-REPORT` wait for the owner; `PRIVACY-NOTICE` is needed anyway.

## What exists today
- No telemetry anywhere. `docs/users/privacy.md` promises "no visitor analytics" and says the page's security policy (`connect-src 'self' blob:`) enforces it.
- Timings are already measured inside the page but never leave it: the loading trace of every file (`CONVROWS.trace`, shown by `diagnosi.js` with phases open/copy/index/decode/write and their times), the "time left" of the index, and the lab measurements of `tests_e2e/misura_*.py` (synthetic files on our machines, not real users).
- One outgoing channel is coming: the report form without account (PR 4438) posts to a Cloudflare Worker that opens a GitHub issue and adds that one host to `connect-src` in the page and in the desktop window. The assistant proxy (`proxy/`) is a second Worker, phase 0 (owner only).

## What to measure (and what never)
Events, each a few fixed fields, sent in one batch at most every 5 minutes and when the tab is hidden:
- `open`: format (`mzML`, `raw`, `wiff`, `d`, ...), size bucket (<10 MB, <100 MB, <1 GB, >1 GB), phase times (from the existing trace), ok / error key (`diag.cause.*`), cancelled.
- `step`: command id from `commands.js` or a panel id (XIC, map, 3D, spectrum, features, export, Flow step id), duration bucket, ok / error key.
- `wait`: any wait over 2 s with what the user was waiting for (the same ids).
- `repeat`: the same command run again within 10 s, an undo right after an action, a panel opened and closed within 3 s (signs of confusion).
- `session`: version, site or app, OS family, browser family, cores and memory buckets, number of files open (bucket), session length bucket.
Never: file or folder names, paths, m/z, RT, intensities, formulas, compound or sample names, search text, free text, screen content, IP address, any id that survives the session. The session id is random and kept only in memory, so nothing is written on the device for the statistics. An allow-list test fails the build if a payload carries a field or value outside the schema (`usage/1`).

## Where the data go, at no cost
- Chosen: one more Cloudflare Worker (`mzlab-usage`, same account as the report form) that validates the batch against `usage/1`, drops the IP, and writes data points to Workers Analytics Engine. The free plan covers the expected volume (writes and SQL reads per day, three months retention); no database to run. Owner steps: create the Worker and its Analytics Engine binding with `wrangler`, like the form.
- Discarded: Plausible (paid), GoatCounter and Umami Cloud (built for page views, third party), PostHog / Google Analytics (heavy scripts, third party, US transfers, session replay), GitHub Pages logs (the project cannot read them).
- Weight: about 3 KB of lazy JavaScript loaded only after the user says yes; no `.wasm` change, no cap touched. The collector only formats events the interface already sees; there is no engine logic in it.

## Consent (GDPR and ePrivacy)
- Art. 5(3) of the ePrivacy Directive, as the EDPB reads it (Guidelines 2/2023, final Oct 2024), covers reading information from the device and sending it, even without cookies. Only the strictly necessary is exempt; statistics are not. The Italian Garante's 2021 cookie guidelines exempt aggregate first-party statistics with masked IP, but the safer reading is the EDPB one.
- So: off by default, one question asked once after the first finished file ("Help make mzLab faster: send anonymous timings?"), a switch in Settings, a "What is sent" view showing the last batch, and the same switch in the desktop app. Opt-out by default is not recommended: likely unlawful in the EU and against the "your files never leave your computer" promise.
- The CLI never sends statistics: it is run by scripts and AI agents and must stay silent on the network. This is the stated limit of the parity rule for this feature.

## What the privacy page needs
Without the statistics, two fixes already: the report form (after PR 4438: text sent to a Cloudflare Worker and published as a public GitHub issue, IP not stored by the project; the `connect-src` sentence must name that host), and a contact line for privacy questions. The assistant proxy needs a paragraph only when it opens to the public (phase 1). With the statistics: what is sent (the list above), that it is off until the user says yes, where it goes (Cloudflare, EU-hosted Analytics Engine not guaranteed: say so), how long it is kept (three months), and how to stop.

## How the owner will read it
`USAGE-REPORT`: a tool that queries the Analytics Engine SQL API (a read-only token as secret) and writes a weekly table: slowest steps (median and 90th percentile) by format and size, most frequent waits over 2 s, repeated actions, errors by key, abandoned loads. Each finding becomes a queue row.
