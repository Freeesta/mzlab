Read docs/coda/BRIEF.md.

# PRIVACY-NOTICE: Privacy page true for the report form and with a contact

**Goal.** `docs/users/privacy.md` (and the short privacy part of `LEGAL.md` if PR 4427 has merged) says exactly what leaves the computer today, with or without the usage statistics.

**Read first.** `docs/users/privacy.md`, `LEGAL.md`, `docs/studies/USAGE_STATS_STUDY.md` (section on the privacy page), `docs/agenti/assistant-proxy.md`.

**Wait for.** PR 4438 (report form without account) merged. If it is still open, stop and say so.

**Change.**
1. The sentence "the page can only connect to its own site (the page's security policy enforces this)" becomes true again: the page connects to its own site and, only when the user presses «Send» in the report panel, to the form host (name it). The text typed is published as a public GitHub issue; the form host processes the IP to deliver the request and the project does not store it (check `tools/feedback-worker/worker.js` still logs nothing).
2. A contact line for privacy questions: the owner chooses the address; until then use the repository's security contact from `SECURITY.md`.
3. The desktop app paragraph lists the same form host next to the update checks.
4. The assistant proxy is not mentioned while `PHASE = "0"` in `proxy/wrangler.toml`; add a note in `docs/agenti/assistant-proxy.md` that opening phase 1 needs a privacy paragraph (IP hashed with a daily salt, prompts forwarded to the provider).
5. If `USAGE-STATS` merged first, keep its paragraph and check it against the schema.

**Done means.** Every network host in `connect-src` of `index.html` and `tauri.conf.json` is named on the privacy page; a pytest checks that (hosts parsed from both CSPs, each found in `privacy.md`).

**Out of scope.** The usage statistics (`USAGE-STATS`), legal advice, a cookie banner (there are no cookies).

**Follow-ups.** Closing step of the brief.
