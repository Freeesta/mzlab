Read docs/coda/BRIEF.md.

# COMMUNITY-CONTRIB: make it easy for outsiders to send files and suggestions

**Goal.** The preprint invites readers to form a community: people who send files from instruments we have not seen and who suggest changes. The repository must be ready before the preprint is public (target 15 Jan 2027). Today `CONTRIBUTING.md` is written for developers, there are three issue forms (bug, question, suggestion) and no way to offer a file.

**Read first.** `CONTRIBUTING.md`, `SECURITY.md`, `.github/ISSUE_TEMPLATE/*`, `docs/agenti/reference-library.md`, `docs/agenti/INDICE.md` (grep "feedback", "issue").

**Do.**
- `CONTRIBUTING.md`: a short top section for non-developers ("I have a file mzLab cannot read", "I have an idea"), before the developer rules. English only, plain words.
- A new issue form `.github/ISSUE_TEMPLATE/file-offer.yml`: instrument model, acquisition mode, software and version that wrote the file, what mzLab did (refused, partial, wrong value), size, and where it can be fetched (link the sender controls, or "I will send it when you reply"). It must NOT accept an attachment of the file itself; the form says so in its first line. Checkboxes the sender must tick: the data may be shared, it holds no personal or confidential data, the sender picks one data licence (default CC0 for files that go in the public examples; "private use only: keep it in the private library" is also allowed).
- Labels (create with a one-off script in `tools/`, listed in the PR body): `file-offer`, `new-instrument`, `suggestion`, `reader-wrong`; the forms apply them. Check `config.yml` keeps blank issues off.
- A page `docs/users/send-files.md` (linked from CONTRIBUTING and from the site's feedback/About text through `lang/` keys): what to send, how to anonymise sample names, what we do with it (private library `tools/library.py`, hash kept, original never changed), what we promise (best effort, no deadline), and that the owner answers on the issue.
- Handling rule for agents in `docs/agenti/`: on a `file-offer` issue, never download or open the file in a public place, never copy values into the issue or PR; hand the file to the private library through the coordinator.
- A test or check (`tools/controlla.py` style) that every form file parses and that the labels named in the forms are in the script list.

**Choices to log.** Default licence CC0 for public examples; why. No upload inside mzLab itself (no tracking, files never leave the computer unless the user sends them).

**Done means.** `pre_pr.py` green; the three links (CONTRIBUTING, form, page) resolve; the PR body lists the labels and says the owner must confirm the licence default.

**Out of scope.** A forum, chat or mailing list; a file-upload server.

**Follow-ups.** Closing step of the brief. After merge, the preprint text (`Community` subsection) names the channel.
