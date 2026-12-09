Read docs/coda/BRIEF.md.

# FEEDBACK-NO-ACCOUNT: Send a bug or suggestion without a GitHub account

**Goal.** Someone with no GitHub account presses «Send» in the Report bug / Suggest panel and a labelled issue (`bug` or `suggestion`) appears in `Freeesta/mzlab`, ready for triage. Site and desktop app, same code.

**Read first.** `mzlab/web/bug-report.js`, `mzlab/web/bug-report-testo.js`, `mzlab/web/bug-report-dati.js`, `tests_e2e/e2e_bug_report.py`, `.github/ISSUE_TEMPLATE/`.

**Why.** Today the panel opens a prefilled GitHub issue form (`bug-report.js`, `urlIssue` in `bug-report-testo.js`), so a user without an account is shut out. The owner wants every report to become an issue that Claude then checks (bugs) or implements (sensible suggestions).

**Chosen way (recommended, cost zero).** A Cloudflare Worker (free plan, 100,000 requests a day) receives one JSON POST and creates the issue with the GitHub REST API, using a fine-grained token limited to `Freeesta/mzlab`, permission «Issues: write» only. No new service for the user, no account for the sender. Alternatives and why not: Tally/Google Forms/Formspree give no issue and send data to a third party; a dedicated mailbox needs a mail account and parsing, and cannot label; GitHub Discussions needs an account; Actions `repository_dispatch` needs a token inside the page, which anyone could steal.

**What the owner does (once, about 10 minutes).**
1. Create a free Cloudflare account (dash.cloudflare.com) and a Worker named `mzlab-feedback`; paste `tools/feedback-worker/worker.js` (this task writes it).
2. On GitHub, Settings, Developer settings, Fine-grained tokens: new token, owner Freeesta, only repository `mzlab`, permission Issues = Read and write, nothing else, 1 year. In the Worker, Settings, Variables, add it as the encrypted secret `GITHUB_TOKEN`.
3. Give the Worker URL to the chat; it goes in one constant (`FEEDBACK_URL`, empty = the button stays hidden and the GitHub link and «Copy» remain).

**Privacy rules (fixed by the site promise).**
- Nothing leaves without the user pressing «Send»; the preview of the exact text is already on screen (same text as «Copy»), the user can untick each diagnostic field.
- No file, no screenshot, no names (bug-report-dati.js already strips them). The Worker accepts only `kind`, `title`, `body` (plain text, at most 6000 characters) and refuses anything else; it stores nothing and logs no IP.
- Offline (also the desktop app): «Send» is disabled with a line saying so; «Copy» and the GitHub link keep working; the text is kept in the field until the network is back (no hidden queue, no automatic retry).
- The CSP `connect-src` and the desktop allow-list get that one host and nothing more; the offline-first claim in the docs names it as the only network call the user can start.

**Worker.** Check origin is `https://freeesta.github.io` or the app; a simple per-IP rate limit (Worker rate-limit binding, 5 a minute); labels `bug` or `suggestion` plus `from-form`; body ends with a line «Sent from the form, no account». Returns the issue number, which the panel shows as a link.

**Done means.** One e2e test with a fake endpoint (payload equals the preview; offline disables Send; no request before the press); a unit test for the Worker; docs line in the privacy page; row in `docs/agenti/` updated. Parity: the same module serves site and app.

**Out of scope.** Attachments; accounts; replies to the sender (the form has an optional «contact» field only if the owner decides so).

**Follow-ups.** Closing step of the brief: the PR body's `## Queue` section lists this row to remove and one row plus prompt text per concrete follow-up.
