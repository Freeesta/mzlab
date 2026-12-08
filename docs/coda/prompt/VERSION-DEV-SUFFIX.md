Read docs/coda/BRIEF.md.

# VERSION-DEV-SUFFIX: between releases the version names the commit

**Goal.** A build that is not exactly a release tag shows `X.Y.Z+<7 hex commit>` (SemVer build metadata) wherever mzLab prints its version for citation or provenance: the citation line, report headers that carry the citation, `--version --json`, the About box. A release build prints plain `X.Y.Z`.

**Why.** The site is deployed from every merge of `main` but says "mzLab 1.0.1" for code that is not the archived 1.0.1 on Zenodo; a cited result cannot be traced to its code from the citation alone (the commit is only in the `prov/1` record).

**Read first.** `crates/mzlab-core/src/cite.rs`, `crates/mzlab-cli/src/citation.rs` and `build.rs` (`MZLAB_COMMIT`), `crates/mzlab-core/src/flow/prov.rs` (why the engine never reads the commit: the `.wasm` bytes must not change per commit), `tools/build_site.py` (`version.js`: `MZLAB_VERSION`, `MZLAB_COMMIT`), `crates/mzlab-desktop/src/release.rs` (`GITHUB_SHA`), `.github/workflows/release.yml` and `pages.yml`.

**Scope.**
- "Is this a release build": a release workflow sets `MZLAB_RELEASE=1` (CLI, app) and `build_site.py --release` (site zip); everything else is a dev build.
- The engine keeps `cite::VERSION` constant; the caller passes the display version in (CLI from `build.rs`, app from its build, site from `version.js`) through the route that renders citations, so the `.wasm` bytes do not change per commit and differential page updates keep working.
- Parity test: site, app and CLI render the same citation line for the same injected commit; a release flag gives plain `X.Y.Z`.
- Unknown commit (local build without git): plain `X.Y.Z+dev`.
- `docs/agenti/release.md` and `CITATION.cff` message unchanged; doc line on how to cite a dev build (concept DOI + full version string).

**Done means.** Dev builds print `X.Y.Z+abc1234` in the four places, release builds print `X.Y.Z`; `.wasm` bytes identical across two commits that only differ in a doc file; `commands --find "version commit" --json` finds `--version`. `python3 tools/pre_pr.py` green. List changed golden files in the PR body (owner approved new bytes for dev builds, 8 Dec 2026).

**Out of scope.** Version DOI lookup from Zenodo.

**Follow-ups.** Closing step of the brief.
