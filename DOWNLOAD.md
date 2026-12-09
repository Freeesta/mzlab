# Download mzLab

mzLab runs in the browser with nothing to install: <https://freeesta.github.io/mzlab/>. The desktop app and the command-line tool are on the [latest release](https://github.com/Freeesta/mzlab/releases/latest) (version 1.0.0 is the first).

## Desktop app
- **Windows**: `mzLab-<version>-Windows.exe`
- **Mac** (Apple silicon and Intel): `mzLab-<version>-Mac.dmg`
- **Linux**: `mzLab-<version>-Linux.AppImage` or `mzLab-<version>-Linux.deb`

`SHA256SUMS` on the release page lists the checksum of every file. Your files never leave your computer. Opening the app the first time on a Mac or on Windows: [`docs/download-app.md`](docs/download-app.md).

## Command line
`mzlab-cli-<system>` for Linux, macOS and Windows, on the same release page; it needs no app. Linux and Mac: `curl -fsSL https://raw.githubusercontent.com/Freeesta/mzlab/main/tools/install.sh | sh` (checks `SHA256SUMS`, installs in `~/.local/bin`). Windows: `curl.exe -LO` the file and `SHA256SUMS`, then compare `Get-FileHash`. A Mac file saved with a browser needs `xattr -d com.apple.quarantine FILE` once. The app contains the same program: `mzlab cli ...`. Use it with Claude: [`docs/use-with-claude.md`](docs/use-with-claude.md).

## Code signing
The project uses the [SignPath Foundation](https://signpath.org) for code signing of the Windows installer. Free code signing is provided by [SignPath.io](https://signpath.io), certificate by the SignPath Foundation. The 1.0.0 installer was published before signing was set up and is not signed; signing starts with the first release after the approval. Policy, roles and privacy: [`docs/code-signing-policy.md`](docs/code-signing-policy.md).

## Source and licence
<https://github.com/Freeesta/mzlab>, MIT licence. Cite mzLab with the DOI [10.5281/zenodo.24946752](https://doi.org/10.5281/zenodo.24946752).
