#!/bin/bash
# Heartbeat of the owner's Mac runner (launchd, every 2 minutes, as the runner user): writes the time into the repository variable MZLAB_MAC_SEEN
# while the runner is up and the Mac is on mains power. desktop.yml sends the macOS build here only when that time is under 10 minutes old.
# The token is a fine-grained one with "Variables: read and write" on Freeesta/mzlab only, in ~/.mzlab-heartbeat-token (mode 600).
set -euo pipefail
tok="$HOME/.mzlab-heartbeat-token"
[ -r "$tok" ] || exit 0
pgrep -u "$(id -u)" -f Runner.Listener >/dev/null || exit 0
pmset -g batt | grep -q "AC Power" || exit 0
curl -fsS -o /dev/null -X PATCH \
  -H "Authorization: Bearer $(cat "$tok")" -H "Accept: application/vnd.github+json" \
  https://api.github.com/repos/Freeesta/mzlab/actions/variables/MZLAB_MAC_SEEN \
  -d "{\"name\":\"MZLAB_MAC_SEEN\",\"value\":\"$(date +%s)\"}"
