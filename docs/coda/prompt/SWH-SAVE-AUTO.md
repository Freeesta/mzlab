Read docs/coda/BRIEF.md.

# SWH-SAVE-AUTO: Software Heritage archive after each release

**Goal.** After a release is published, the workflow asks Software Heritage to save the repository (step 5 of the owner's list in `docs/agenti/release.md`, today by hand).

**Why.** The archived snapshot gives a SWHID that journals (JOSS, others) accept beside the Zenodo DOI; doing it by hand is forgotten.

**Read first.** `docs/agenti/release.md` (owner's steps), `.github/workflows/release.yml` (job that publishes, PR 4319), Software Heritage "save code now" API docs (`/api/1/origin/save/git/url/<url>/`, anonymous, rate limited; read the current docs before coding).

**Scope.**
- A last job in `release.yml`, after publication only: one POST with retries and backoff, then prints the request id and status. Never fails the release: a failure is a warning annotation with the reason.
- a new `swh_save.py` in `tools/` holding the call (`--json` with `status`, `request_id`; `--dry-run` prints the URL; exit 0 accepted, 4 network, 6 refused), tested with a recorded answer.
- Remove step 5 from the owner's list; doc line on where to find the SWHID.

**Done means.** Dry run in CI shows the request; tool tests green; `python3 tools/pre_pr.py` green.

**Out of scope.** Writing the SWHID into `CITATION.cff`.

**Follow-ups.** Closing step of the brief.
