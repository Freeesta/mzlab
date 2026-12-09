Read docs/coda/BRIEF.md.

# PRIVACY-ASSISTANT: privacy page and guard ready before the public assistant opens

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
