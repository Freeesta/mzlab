#!/usr/bin/env python3
"""Release notes of the GitHub release: a download table (Windows / Mac / Linux) on top, then the CHANGELOG.md section.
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
        "| Windows | Mac | Linux |\n"
        "|---|---|---|\n"
        f"| [Installer (.exe)]({url('windows')}) | [Disk image (.dmg)]({url('mac')}) "
        f"| [AppImage]({url('appimage')}) · [.deb]({url('deb')}) |\n\n"
        f"Command line for AI agents and servers (static Linux binaries, any distro): [`{n['cli_x86_64']}`]({url('cli_x86_64')}) · "
        f"[`{n['cli_aarch64']}`]({url('cli_aarch64')}); macOS (unsigned): [`{n['cli_mac']}`]({url('cli_mac')}) on Apple silicon · "
        f"[`{n['cli_mac_intel']}`]({url('cli_mac_intel')}) on Intel (macOS 10.12 or later); 64-bit Windows 10 or 11 (unsigned): "
        f"[`{n['cli_win']}`]({url('cli_win')}); "
        "verify with `SHA256SUMS`, or install with `tools/install.sh` (docs/agenti/cli-agenti.md).\n\n"
        f"On a Mac, make the command line runnable once, in Terminal: `chmod +x {n['cli_mac']}` and "
        f"`xattr -d com.apple.quarantine {n['cli_mac']}` (it is not inside the app; it is a separate file).\n\n"
        f"`{n['sito']}` is a copy of the website to host yourself or open offline; `{n['sbom']}` holds the software bills of materials "
        "and `SHA256SUMS` the checksums of every file.\n\n"
        "Code signing: the project uses the [SignPath Foundation](https://signpath.org) for code signing of the Windows installer "
        "(free code signing provided by [SignPath.io](https://signpath.io), certificate by the SignPath Foundation); "
        f"[code signing policy](https://github.com/{repo}/blob/main/docs/code-signing-policy.md).\n\n" + changelog.strip() + "\n"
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
