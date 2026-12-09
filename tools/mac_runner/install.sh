#!/bin/bash
# Installs the owner's Mac as a GitHub Actions runner of Freeesta/mzlab (label mzlab-mac) for the macOS build of app-main.yml only.
# Run once, in Terminal, by the owner (an admin): bash tools/mac_runner/install.sh   (asks for the Mac password; needs gh logged in as the repository owner)
# What it does: a hidden standard user `mzlabci` (no admin rights, none of the owner's files), Rust and the runner in that user's home, two launchd
# daemons running as that user (the runner, and the heartbeat every 2 minutes), the job-started hook that refuses anything but main.
# Undo everything: bash tools/mac_runner/uninstall.sh. Steps and security: docs/agenti/ci-mac-runner.md.
set -euo pipefail
REPO=Freeesta/mzlab
U=mzlabci
HERE="$(cd "$(dirname "$0")" && pwd)"
H="/Users/$U"
R="$H/actions-runner"

[ "$(uname -s)" = Darwin ] || { echo "macOS only" >&2; exit 2; }
command -v gh >/dev/null || { echo "gh is missing: brew install gh, then gh auth login" >&2; exit 2; }
xcode-select -p >/dev/null 2>&1 || { echo "Xcode command line tools are missing: xcode-select --install, then run this again" >&2; exit 2; }
[ -n "${MZLAB_HEARTBEAT_TOKEN:-}" ] || { echo "Set MZLAB_HEARTBEAT_TOKEN to the fine-grained token (Variables: read and write, $REPO only); see the doc" >&2; exit 2; }

echo "1/6 user $U (hidden, standard, random password nobody needs)"
if ! id "$U" >/dev/null 2>&1; then
  sudo sysadminctl -addUser "$U" -fullName "mzLab CI runner" -password "$(openssl rand -base64 24)" -home "$H"
  sudo createhomedir -c -u "$U" >/dev/null
  sudo dscl . create "/Users/$U" IsHidden 1
fi
as() { sudo -u "$U" -H bash -lc "$1"; }

echo "2/6 Rust for $U"
as 'command -v rustup >/dev/null || curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --no-modify-path'

echo "3/6 the runner (latest osx-arm64 release of actions/runner, SHA-256 checked against its release notes)"
tag=$(gh api repos/actions/runner/releases/latest --jq .tag_name); v=${tag#v}
file="actions-runner-osx-arm64-$v.tar.gz"
sum=$(gh api repos/actions/runner/releases/latest --jq .body | grep -oE "osx-arm64[^0-9a-f]*[0-9a-f]{64}" | grep -oE "[0-9a-f]{64}" | head -n 1)
[ -n "$sum" ] || { echo "no SHA-256 for $file in the release notes" >&2; exit 1; }
as "mkdir -p '$R' && cd '$R' && curl -fsSL -o '$file' 'https://github.com/actions/runner/releases/download/$tag/$file' \
    && echo '$sum  $file' | shasum -a 256 -c - && tar xzf '$file' && rm '$file'"

echo "4/6 hook and heartbeat"
sudo install -o "$U" -m 755 "$HERE/job_started.sh" "$HERE/heartbeat.sh" "$H/"
printf '%s' "$MZLAB_HEARTBEAT_TOKEN" | sudo -u "$U" tee "$H/.mzlab-heartbeat-token" >/dev/null
sudo chmod 600 "$H/.mzlab-heartbeat-token"
as "printf 'ACTIONS_RUNNER_HOOK_JOB_STARTED=$H/job_started.sh\nPATH=$H/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin\n' > '$R/.env'"
gh api -X POST "repos/$REPO/actions/variables" -f name=MZLAB_MAC_SEEN -f value=0 >/dev/null 2>&1 || true

echo "5/6 register with $REPO (label mzlab-mac)"
tok=$(gh api -X POST "repos/$REPO/actions/runners/registration-token" --jq .token)
as "cd '$R' && ./config.sh --unattended --replace --url https://github.com/$REPO --token '$tok' --name 'mzlab-mac-$(hostname -s)' --labels mzlab-mac --work _work"

echo "6/6 launchd daemons (start at boot, run as $U)"
daemon() {  # label, program, extra keys
  sudo tee "/Library/LaunchDaemons/$1.plist" >/dev/null <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>$1</string>
<key>UserName</key><string>$U</string>
<key>WorkingDirectory</key><string>$H</string>
<key>ProgramArguments</key><array><string>/bin/bash</string><string>$2</string></array>
<key>StandardOutPath</key><string>$H/$1.log</string><key>StandardErrorPath</key><string>$H/$1.log</string>
$3
</dict></plist>
PLIST
  sudo launchctl bootout "system/$1" 2>/dev/null || true
  sudo launchctl bootstrap system "/Library/LaunchDaemons/$1.plist"
}
daemon dev.mzlab.runner "$R/run.sh" "<key>RunAtLoad</key><true/><key>KeepAlive</key><true/>"
daemon dev.mzlab.heartbeat "$H/heartbeat.sh" "<key>StartInterval</key><integer>120</integer>"
echo "Done. The runner shows as Idle under Settings > Actions > Runners of $REPO; the macOS build of the next app-main run goes to this Mac when it is on."
