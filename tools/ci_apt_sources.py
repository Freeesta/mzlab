#!/usr/bin/env python3
"""Makes sure apt on a Linux CI runner can see the Ubuntu archive before `playwright install --with-deps`.

Usage: python tools/ci_apt_sources.py [--playwright BROWSER]   (does nothing outside Linux)
With --playwright it then installs the system packages of the browser and downloads the browser, like `playwright install --with-deps`, but the apt part
has a time limit: the Ubuntu mirror of the runners sometimes serves 60 kB/s (36 MB in 10 min 34 s, run 49616873986), so after DEPS_LIMIT seconds it is
stopped, the sources move to archive.ubuntu.com and apt resumes the files it has.
The runner image ubuntu-26.04 20261207.23 came without a working Ubuntu archive source: `apt-get update` read
only the Microsoft repository and the font packages Playwright asks for had no candidate (exit 100 before any
test). When that happens this tool prints what apt has, adds the archive of the running release and updates again.
On a healthy image it only runs `apt-get update`.
"""
import glob
import os
import subprocess
import sys

DEPS_LIMIT = 240  # seconds the first attempt of `playwright install-deps` may take (about 40 s on a healthy mirror)
DEPS_LIMIT_LAST = 900
OLD_MIRRORS = ("mirror+file:/etc/apt/apt-mirrors.txt", "http://azure.archive.ubuntu.com/ubuntu/", "http://azure.archive.ubuntu.com/ubuntu")
NEW_MIRROR = "http://archive.ubuntu.com/ubuntu/"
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


def other_mirror(text):
    """The text of an apt source file with the runner mirror replaced by the canonical archive (the same text when it names none)."""
    for old in OLD_MIRRORS:
        text = text.replace(old, NEW_MIRROR.rstrip("/") if old.endswith("ubuntu") else NEW_MIRROR)
    return text


def deps_command(browser, limit):
    """`sudo timeout` stops the whole process group (playwright and the apt-get below it) after LIMIT seconds; exit 124 means it did."""
    return ["sudo", "timeout", "-k", "10", str(limit), "env", f"PATH={os.environ.get('PATH', '')}", sys.executable, "-m", "playwright", "install-deps", browser]


def switch_mirror():
    """Point every apt source of the runner at archive.ubuntu.com and read the lists again."""
    for path in sorted(glob.glob("/etc/apt/sources.list") + glob.glob("/etc/apt/sources.list.d/*")):
        try:
            with open(path, encoding="utf-8") as f:
                old = f.read()
        except OSError:
            continue
        new = other_mirror(old)
        if new != old:
            subprocess.run(["sudo", "tee", path], input=new, text=True, stdout=subprocess.DEVNULL, check=True)
    # an install stopped by `timeout` can leave dpkg half done: finish it, and bound both steps (the refresh may be slow too)
    sh("sudo", "timeout", "-k", "10", "120", "dpkg", "--configure", "-a")
    return sh("sudo", "timeout", "-k", "10", "120", "apt-get", "update")


def install_playwright(browser, run=subprocess.run, mirror=switch_mirror):
    """System packages (time-limited, one retry on another mirror) and then the browser itself. Returns the exit code."""
    first = run(deps_command(browser, DEPS_LIMIT))
    if first.returncode == 124:
        print(f"::warning::the apt mirror of the runner is too slow (no end after {DEPS_LIMIT} s): moving to {NEW_MIRROR}")
        mirror()
        first = run(deps_command(browser, DEPS_LIMIT_LAST))
    if first.returncode != 0:
        print(f"::error::playwright install-deps {browser} failed ({first.returncode})")
        return first.returncode
    return run([sys.executable, "-m", "playwright", "install", browser]).returncode


def main():
    if not sys.platform.startswith("linux") or not os.path.exists("/etc/os-release"):
        # macOS and Windows have no apt: only the browser (and its own dependencies) is installed there
        if "--playwright" in sys.argv:
            return subprocess.run([sys.executable, "-m", "playwright", "install", "--with-deps", sys.argv[sys.argv.index("--playwright") + 1]]).returncode
        return 0
    sh("sudo", "apt-get", "update")
    if probe():
        print(f"apt sources: ok ({PROBE} has a candidate)")
        return after_sources()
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
        return after_sources()
    print(f"::error::apt still has no candidate for {PROBE} after adding the Ubuntu archive")
    return 1


def after_sources():
    """The browser to install when --playwright BROWSER was given, else nothing more."""
    if "--playwright" in sys.argv:
        return install_playwright(sys.argv[sys.argv.index("--playwright") + 1])
    return 0


if __name__ == "__main__":
    sys.exit(main())
