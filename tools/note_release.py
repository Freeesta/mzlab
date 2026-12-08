#!/usr/bin/env python3
"""Release notes of the GitHub release: a download table (Windows / Mac / Linux), the DOI and the signing line on top, then the CHANGELOG.md section, then the technical files.
Also the single place that names the release files, so release.yml and the table cannot drift apart. Used by release.yml (job `bozza`).

    python3 tools/note_release.py --tag v1.0.0 --repo Freeesta/mzlab --notes NOTE.md > RELEASE_NOTES.md
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path


def nomi(version: str) -> dict[str, str]:
    """Names of the files attached to the release of `version` (X.Y.Z, no leading v)."""
    p = f"mzLab-{version}-"
    return {
        "windows": p + "Windows.exe",
        "mac": p + "Mac.dmg",
        # what the app's self-update installs on macOS (tools/updater_manifest.py); the others install the .exe and the AppImage above
        "mac_update": p + "Mac.app.tar.gz",
        "appimage": p + "Linux.AppImage",
        "deb": p + "Linux.deb",
        # Fixed names (no version), so tools/install.sh reaches them at releases/latest/download/.
        "cli_x86_64": "mzlab-cli-linux-x86_64",
        "cli_aarch64": "mzlab-cli-linux-aarch64",
        "cli_mac": "mzlab-cli-macos-aarch64",
        "cli_mac_intel": "mzlab-cli-macos-x86_64",
        "cli_win": "mzlab-cli-windows-x86_64.exe",
        "sito": p + "sito.zip",
        "sbom": p + "sicurezza-SBOM.zip",
    }


def testo(tag: str, repo: str, changelog: str) -> str:
    n = nomi(tag.removeprefix("v"))
    url = lambda k: f"https://github.com/{repo}/releases/download/{tag}/{n[k]}"  # noqa: E731
    return (
        "## Download the app\n\n"
        "| System | File |\n"
        "|---|---|\n"
        f"| Windows 10 or 11 | [Installer (.exe)]({url('windows')}) |\n"
        f"| macOS | [Disk image (.dmg)]({url('mac')}) |\n"
        f"| Linux | [AppImage]({url('appimage')}) for any distribution, [.deb]({url('deb')}) for Debian and Ubuntu |\n\n"
        "The Windows and Mac installers are not signed yet, so the system may warn the first time you open them "
        "(steps in `docs/download-app.md`). Free signing of the Windows installer by [SignPath.io](https://signpath.io), "
        "certificate by the [SignPath Foundation](https://signpath.org), will be used once approved.\n\n"
        "The website needs no download: <https://freeesta.github.io/mzlab/>.\n\n"
        "To cite mzLab, use the DOI of all versions: [10.5281/zenodo.24946752](https://doi.org/10.5281/zenodo.24946752).\n\n"
        "## What changed\n\n" + changelog.strip() + "\n\n"
        "---\n\n"
        "## Other files\n\n"
        f"- Command line for Linux, any distribution: [`{n['cli_x86_64']}`]({url('cli_x86_64')}), [`{n['cli_aarch64']}`]({url('cli_aarch64')})\n"
        f"- Command line for macOS (unsigned): [`{n['cli_mac']}`]({url('cli_mac')}) for Apple silicon, "
        f"[`{n['cli_mac_intel']}`]({url('cli_mac_intel')}) for Intel (macOS 10.12 or later)\n"
        f"- Command line for 64-bit Windows 10 or 11 (unsigned): [`{n['cli_win']}`]({url('cli_win')})\n"
        f"- `{n['sito']}`: a copy of the website to host yourself or open offline\n"
        f"- `{n['sbom']}`: software bills of materials; `SHA256SUMS`: checksums of every file\n\n"
        f"On a Mac, make the command line runnable once, in Terminal: `chmod +x {n['cli_mac']}` and "
        f"`xattr -d com.apple.quarantine {n['cli_mac']}`. Or install it with `tools/install.sh` (`docs/agenti/cli-agenti.md`).\n"
    )


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--tag", required=True, help="vX.Y.Z")
    ap.add_argument("--repo", required=True, help="owner/name")
    ap.add_argument("--notes", required=True, type=Path, help="the CHANGELOG section (tools/versione.py --note)")
    a = ap.parse_args(argv)
    sys.stdout.write(testo(a.tag, a.repo, a.notes.read_text(encoding="utf-8")))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
