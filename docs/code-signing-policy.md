# Code signing policy

Free code signing for the Windows installer of mzLab is provided by [SignPath.io](https://signpath.io), certificate by the [SignPath Foundation](https://signpath.org).

## What is signed
Only the Windows installer (`mzLab-<version>-Windows.exe`) of a published mzLab release, built by the `release` workflow from the public repository <https://github.com/Freeesta/mzlab>. Nothing else is signed: not the rolling `app-prebuilt` builds, not the command-line binaries, not third-party code. The 1.0.0 installer was published before signing was set up and is not signed; signing starts with the first release after the SignPath Foundation approval. Every signed file is built from the source of this repository on GitHub-hosted runners, from the tagged commit.

## Roles
- **Authors** (commit to the repository): [Freeesta](https://github.com/Freeesta)
- **Reviewers** (review changes from people who are not authors): [Freeesta](https://github.com/Freeesta)
- **Approvers** (approve every signing request by hand): [Freeesta](https://github.com/Freeesta)

Everyone with these roles uses multi-factor authentication on GitHub and on SignPath. A signing request is never approved automatically.

## Privacy
mzLab opens and analyses your files on your computer and sends them nowhere. The desktop app contacts the network only for these functions, none of which sends your data or files:
- Once a day at start, a silent check of the published site (`https://freeesta.github.io/mzlab/static/manifest.json`) to see whether a newer web part exists. Nothing is downloaded until you press "Check for updates".
- If you turn on "Tell me about newer builds" in Settings, once a day a request to `https://api.github.com/repos/Freeesta/mzlab/releases/latest`. It is off by default.
- The optional assistant is off by default and sends a request only after you turn it on in Settings and give consent.

## Installing and removing
The installer asks before it changes anything outside its own folder. Uninstall from Windows Settings, Apps. Removing the app leaves your data files alone.

## Reporting a problem
Report a signed file you think is wrong, or a violation of this policy, through [SECURITY.md](../SECURITY.md) or an issue in the repository.
