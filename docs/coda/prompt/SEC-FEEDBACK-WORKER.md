Read docs/coda/BRIEF.md.

# SEC-FEEDBACK-WORKER: the no-account report form cannot be used to spam or notify people

**Goal.** The report panel (PR 4438) posts to a Cloudflare Worker that opens an issue with the owner's GitHub token. The Worker has no rate limit (the `Origin` header is forged by any script), reads the whole request before the size check, and writes the text as it is: `@name` notifies a person, `#123` and URLs auto-link, and control characters pass. Put the Worker in the repo (`tools/feedback-worker/worker.js` if PR 4438 did not) with: a content-type and size check before parsing, a rate limit by IP (Workers `ratelimit` binding, 5 per minute), control characters removed, `@` before a letter and `#` before a digit broken by a zero-width space, `http(s)://` broken the same way, no error text of GitHub echoed. Add a node test (`node --test`, a fake `fetch` and a fake `RATE`) in the pattern of `proxy/test/`.

**Read first.** `docs/agenti/assistant-proxy.md` (same host, same kind of limits), `mzlab/web/bug-report.js`, `bug-report-testo.js` (`FEEDBACK_URL`, `FEEDBACK_MAX`), `tests/test_llm_csp.py`.

**Done means.** tests: oversized, wrong content type, extra key, 6th request in a minute, `@user` and `#1` in title and body; the form text the site sends is unchanged for plain text. A hardened draft is in the project files (`feedback/worker-hardened.js`): start from it. Deploying is the owner's step (Cloudflare account); the PR body lists the `wrangler.toml` lines.

**Out of scope.** A captcha (add Turnstile only if the rate limit is not enough, as for the assistant proxy); the `workers.dev` subdomain carries the owner's name: say so in the PR body, a custom name is the owner's choice.

**Follow-ups.** Closing step of the brief.
