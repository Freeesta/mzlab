# Release checklist v1.0.2

Ticked for 1.0.2 after the checks of `tools/gate_release.py` (maps, guides, readmes, versions, notes) passed.

## Maps
- [x] `python3 tools/indice.py --verify` is green; `graphify-out` updated if present
- [x] every area file of `docs/agenti/` is cited in §5 of `CLAUDE.md`

## Guides for agents
- [x] every step of `mzlab-cli flow steps` has its row in `docs/agenti/cli.md`
- [x] `docs/agenti/for-agents.md` and `llms.txt` (if it exists) cite only existing commands

## Guides for us
- [x] `CLAUDE.md` and `docs/agenti/` describe the current state (no «now…», «it used to be…»)
- [x] `docs/agenti/release.md` mirrors `release.yml`

## Readmes of everything
- [x] every crate has a non-empty `README.md`
- [x] the root `README.md` and `CITATION.cff` are up to date

## Versions
- [x] `python3 tools/versione.py` is green (Cargo.toml, tauri.conf.json, CITATION.cff, `.zenodo.json`)

## Release notes
- [x] `CHANGELOG.md` has the section `## [1.0.2]` in English, with no leftover «Unreleased»
- [x] `python3 tools/versione.py --note v1.0.2` prints the notes
