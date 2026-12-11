Read docs/coda/BRIEF.md.

# PRIVACY-PAGE: one privacy page that is complete

**Goal.** One chat, one PR, 2 parts that touch the same files (they were separate rows until 11 Dec 2026). Each part's full text (files, measures, done criterion) is in `docs/coda/parti/PRIVACY-PAGE.md`; read it first.

1. **PRIVACY-ASSISTANT**: `docs/users/privacy.md` says today "files never leave your computer" and "the page can only connect to its own site". The public assistant (`proxy/`, Cloudflare Worker forwarding to the model provider, `docs/agenti/assistant-proxy.md`) would break both sentences the day it is switched on. Write the privacy text for that day (what is sent: the chat text and the tool results the assistant reads; to whom: Cloudflare and the model provider; what is kept: nothing in logs, daily salted IP hash for limits; how to avoid it: do not open the assistant) behind the same switch that opens the assistant, and add a test that fails if the site's `connect-src` allows the proxy origin while the privacy page still says "only its own site".
2. **PRIVACY-NOTICE**: `docs/users/privacy.md` (and the short privacy part of `LEGAL.md` if PR 4427 has merged) says exactly what leaves the computer today, with or without the usage statistics.

**Read first.** `docs/coda/parti/PRIVACY-PAGE.md`, then the files and area docs each part names.

**Done means.** Every part is done as its own text says, or the PR body closes it with the evidence (already on main, blocked, obsolete). One push when green locally; `python3 tools/pre_pr.py` green.

**Out of scope.** Anything the parts do not name.

**Follow-ups.** Closing step of the brief: `Remove: PRIVACY-PAGE`.
