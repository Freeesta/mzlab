#!/usr/bin/env python3
"""Makes sure apt on a Linux CI runner can see the Ubuntu archive before `playwright install --with-deps`.

Usage: python tools/ci_apt_sources.py   (no arguments; does nothing outside Linux)
The runner image ubuntu-26.04 20261207.23 came without a working Ubuntu archive source: `apt-get update` read
only the Microsoft repository and the font packages Playwright asks for had no candidate (exit 100 before any
test). When that happens this tool prints what apt has, adds the archive of the running release and updates again.
On a healthy image it only runs `apt-get update`.
"""
import glob
import os
import subprocess
import sys

PROBE = "fonts-unifont"  # one of the packages `playwright install --with-deps` installs, from `universe`
EXTRA = "/etc/apt/sources.list.d/mzlab-ubuntu-archive.sources"


def has_candidate(policy):
    """True when the output of `apt-cache policy PACKAGE` names a version that can be installed."""
    for line in policy.splitlines():
        key, _, value = line.strip().partition(":")
        if key == "Candidate":
            return value.strip() not in ("", "(none)")
    return False


def codename(os_release):
    """VERSION_CODENAME of an /etc/os-release text ("" when absent)."""
    for line in os_release.splitlines():
        if line.startswith("VERSION_CODENAME="):
            return line.split("=", 1)[1].strip().strip('"')
    return ""


def sources_text(name):
    """A deb822 source for the release `name`: the mirror the runner images use, every component."""
    return (
        "Types: deb\n"
        "URIs: http://azure.archive.ubuntu.com/ubuntu/\n"
        f"Suites: {name} {name}-updates {name}-security\n"
        "Components: main universe restricted multiverse\n"
        "Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg\n"
    )


def sh(*cmd):
    return subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")


def probe():
    return has_candidate(sh("apt-cache", "policy", PROBE).stdout)


def main():
    if not sys.platform.startswith("linux") or not os.path.exists("/etc/os-release"):
        return 0
    sh("sudo", "apt-get", "update")
    if probe():
        print(f"apt sources: ok ({PROBE} has a candidate)")
        return 0
    print(f"::warning::apt has no candidate for {PROBE}: adding the Ubuntu archive ({EXTRA})")
    for path in sorted(glob.glob("/etc/apt/sources.list") + glob.glob("/etc/apt/sources.list.d/*")):
        print(f"--- {path}")
        try:
            with open(path, encoding="utf-8", errors="replace") as f:
                print(f.read().rstrip())
        except OSError as e:
            print(f"(unreadable: {e})")
    with open("/etc/os-release", encoding="utf-8") as f:
        name = codename(f.read())
    if not name:
        print("::error::no VERSION_CODENAME in /etc/os-release")
        return 1
    subprocess.run(["sudo", "tee", EXTRA], input=sources_text(name), text=True, stdout=subprocess.DEVNULL, check=True)
    out = sh("sudo", "apt-get", "update")
    print(out.stdout, end="")
    if probe():
        print(f"apt sources: repaired ({PROBE} has a candidate)")
        return 0
    print(f"::error::apt still has no candidate for {PROBE} after adding the Ubuntu archive")
    return 1


if __name__ == "__main__":
    sys.exit(main())
