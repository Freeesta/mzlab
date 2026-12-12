#!/bin/sh
# Git pre-push hook (installed by tools/installa_hook.py): runs the cheap checks of the CI and refuses the push when they fail.
# Skip it once with `git push --no-verify`; a push that only deletes a remote branch is never checked.
# It also warns (never refuses) when the CI of the commit being replaced is still running with nothing red (tools/ci_attesa.py).
root=$(git rev-parse --show-toplevel) || exit 0
remote=""
while read -r _ local_sha _ remote_sha; do
  [ "$local_sha" = "0000000000000000000000000000000000000000" ] && exit 0
  remote="$remote_sha"
done
cd "$root" || exit 0
[ -n "$remote" ] && [ -f tools/ci_attesa.py ] && python3 tools/ci_attesa.py "$remote" </dev/null
exec python3 tools/pre_pr.py --fast
