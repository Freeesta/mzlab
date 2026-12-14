# PRIVACY-PAGE: parts

The full prompts of the rows merged into `PRIVACY-PAGE` on 11 Dec 2026, unchanged. Archived after completion in [#4703](https://github.com/Freeesta/mzlab/pull/4703).

## PRIVACY-ASSISTANT: privacy page and guard ready before the public assistant opens

**Goal.** `docs/users/privacy.md` says today "files never leave your computer" and "the page can only connect to its own site". The public assistant (`proxy/`, Cloudflare Worker forwarding to the model provider, `docs/agenti/assistant-proxy.md`) would break both sentences the day it is switched on. Write the privacy text for that day (what is sent: the chat text and the tool results the assistant reads; to whom: Cloudflare and the model provider; what is kept: nothing in logs, daily salted IP hash for limits; how to avoid it: do not open the assistant) behind the same switch that opens the assistant, and add a test that fails if the site's `connect-src` allows the proxy origin while the privacy page still says "only its own site".

**Why.** Strategy study of 9 Dec 2026 (owner): privacy is the strongest public promise of mzLab; it must stay true when the assistant ships (Flow and the assistant are hidden until the owner says otherwise).

**Read first.** `docs/users/privacy.md`, `docs/agenti/assistant-proxy.md`, `docs/agenti/llm-choices.md`, the CSP in `mzlab/web/index.html` and how it is built, `proxy/wrangler.toml`.

**Scope.**
- The new text lives where the switch can show it (a `lang/` key shown in the assistant's first-use panel, plus a section of `privacy.md` marked for when the assistant is on).
- The consistency test (CSP vs privacy wording), in `tests/`.
- Desktop app: same check for its connections.

**Done means.** 1. With the assistant off, nothing visible changes. 2. The test fails on a CSP that allows the proxy with the old wording. 3. `python3 tools/pre_pr.py` green.

**Out of scope.** Switching the assistant on; choosing the provider.

**Follow-ups.** Closing step of the brief.

## PRIVACY-NOTICE: Privacy page true for the report form and with a contact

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
