# Move to the mzCommons organization

Plan for moving `Freeesta/mzlab` to the GitHub organization `mzCommons` (Free plan first, Team plan after). Nothing is moved by the preparation PR: the code accepts both addresses so nothing breaks before or after the move.

## What the code does now
- **Two sites.** `update.rs` has `SITES = [SITE_NEW, SITE_OLD]`. The first that answers is kept for the whole update. Before the move the new one answers 404 and the old one is used. After the move the old one shows the notice page and the new one is used.
- **Two release APIs.** `release::check_any` asks `mzCommons/mzlab` first, then `Freeesta/mzlab`.
- **Two updater endpoints** in `tauri.conf.json` (new first). The native updater falls back to the next one.
- **Download hosts** allow `mzcommons.github.io`.
- **Pages workflow** runs in `Freeesta/mzlab` and in `mzCommons/mzlab` (forks stay excluded).
- **Notice page** for the old address: `tools/moved_stub/` (see below).

## Known losses (cannot be fixed from this repo)
- **Apps built before this PR** ask `api.github.com/repos/Freeesta/mzlab`. After the transfer GitHub answers with a redirect they do not follow, so they never see a new release. They also read the web manifest at the old address, which will be the notice page. They keep working with their embedded web part. Users must install the new app by hand. Say so in the release notes of the last release before the move.
- **Site data.** OPFS and localStorage belong to the origin. `mzcommons.github.io` cannot read what `freeesta.github.io` saved. Way to migrate: Settings, Data and privacy, "Export all my data" at the old address, then "Import my data" at the new one (both exist: `esporta-dati.js`, `importa-dati.js`). The notice page tells users this. Open item: a one-time banner on the old site, in the week before the move, that links to the export.
- **Pages is not redirected** by the transfer. The old path `freeesta.github.io/mzlab/` must be served by the notice page.

## Notice page at the old address
Pages for a user site serve the path `/mzlab/` from the repository `Freeesta/Freeesta.github.io`. Do NOT recreate `Freeesta/mzlab` after the transfer: it deletes the git and web redirects.
1. Create the public repo `Freeesta/Freeesta.github.io`.
2. Copy `tools/moved_stub/*` (with `.nojekyll`) into its folder `mzlab/`, and add an empty `index.html` at its root only if the root must answer too.
3. Pages: deploy from branch `main`, folder `/`.
4. `sw.js` in that folder replaces the old service worker (it unregisters itself and reloads the open pages).
5. Check `https://freeesta.github.io/mzlab/`, `.../mzlab/anything` (the 404 page is the same notice) and that `https://freeesta.github.io/qqq/` still shows its own notice.

## Night checklist
Owner steps first, each with its link. Our steps follow in the same order.

**Before the night (day before)**
1. Last release published by the coordinator, with the line about old apps (above). Then pause the nightly releases.
2. Owner: Zenodo. Open https://zenodo.org/account/settings/github/ and check that the repository is listed. After the move, switch it on for the organization (step 9). The DOI does not change.
3. Our step: freeze merges (no auto-merge) and close or park open PRs that cannot wait. Agent claims released with `tools/cloud_claims.py`.
4. Our step: save the secrets list (names only) from https://github.com/Freeesta/mzlab/settings/secrets/actions.

**The move**
5. Owner: https://github.com/Freeesta/mzlab/settings → Danger Zone → Transfer ownership → `mzCommons`. Type the repository name to confirm.
6. Owner: in the organization, accept and check https://github.com/organizations/mzCommons/settings/billing (plan). For the Team plan: https://github.com/organizations/mzCommons/billing/plans.
7. Owner: Pages source = "GitHub Actions" at https://github.com/mzCommons/mzlab/settings/pages.
8. Owner: install the apps on the organization: Claude https://github.com/apps/claude/installations/select_target, CodeRabbit https://github.com/apps/coderabbitai, Codex (from its own settings). Give them access to `mzlab` and `mzlab-dati` only.
9. Owner: Zenodo switch on `mzCommons/mzlab` at https://zenodo.org/account/settings/github/ (connect the organization first if asked).
10. Owner: check Actions secrets and variables, branch protection and "Allow auto-merge" on the moved repo: https://github.com/mzCommons/mzlab/settings/branches.
11. Owner: create `Freeesta/Freeesta.github.io` (notice page, section above): https://github.com/new
12. Owner: Cloudflare Worker `mzlab-feedback`: replace the GitHub token (it must reach the new repo) and `ALLOWED` origin if it lists the site: https://dash.cloudflare.com/ → Workers → mzlab-feedback → Settings → Variables. Keep the old origin too for one month.
13. Our step: run the Pages workflow once on `main` of the new repo and open `https://mzcommons.github.io/mzlab/` (smoke).
14. Our step: check that `git clone https://github.com/Freeesta/mzlab` still redirects, and `mzlab-dati` access of the workflows (token of the private repo must also cover the new owner).

**After the move (same night, one PR)**
15. Our step: merge the strings PR (branch `claude/org-move-strings`) once the transfer is done.
    - It switches `SITE` (app, Help menu), `CITATION.cff`, `.zenodo.json`, `codemeta.json`, `docs/biotools.json`, README, AGENTS, DOWNLOAD and SECURITY to the new owner. The DOI stays.
    - `SITE_OLD`, `API`, the old updater endpoint and the app id `io.github.freeesta.mzlab` stay: changing the id would lose the data of installed apps.
    - Links `github.com/Freeesta/mzlab/...` in the code and the site keep working through the GitHub redirect; replace them later in a normal cleanup.
    - Generated help and golden text with the repo URL (`citation.rs`, `cite.rs`) change then too, with their tools.
16. Our step: update the project settings (repository list) of the Claude project and `tools/dati_percorsi.py` if it names the owner.
17. Our step: unblock merges, resume nightly releases, tell the coordinator.

**Do not**: create `Freeesta/mzlab` again; delete the old origin Worker setting early; change the repository name during the transfer.
