#!/bin/bash
# Removes the Mac runner of install.sh: the two daemons, the runner's registration on Freeesta/mzlab and the user mzlabci with its home.
set -uo pipefail
REPO=Freeesta/mzlab
U=mzlabci
for d in dev.mzlab.runner dev.mzlab.heartbeat; do
  sudo launchctl bootout "system/$d" 2>/dev/null; sudo rm -f "/Library/LaunchDaemons/$d.plist"
done
if [ -d "/Users/$U/actions-runner" ]; then
  tok=$(gh api -X POST "repos/$REPO/actions/runners/remove-token" --jq .token)
  sudo -u "$U" -H bash -c "cd /Users/$U/actions-runner && ./config.sh remove --token '$tok'"
fi
gh api -X DELETE "repos/$REPO/actions/variables/MZLAB_MAC_SEEN" 2>/dev/null
id "$U" >/dev/null 2>&1 && sudo sysadminctl -deleteUser "$U"
echo "Removed. GitHub's own macOS runner builds the app again (it already did whenever the Mac was off)."
