#!/bin/sh
# Git pre-push hook (installed by tools/installa_hook.py): runs the cheap checks of the CI and refuses the push when they fail.
# Skip it once with `git push --no-verify`; a push that only deletes a remote branch is never checked.
# It also warns (never refuses) when the CI of the commit being replaced is still running with nothing red (tools/ci_attesa.py).
root=$(git rev-parse --show-toplevel) || exit 0
remote=""
while read -r _ local_sha destination remote_sha; do
  # A lease update has no project files. Starting a worker must precede its first check.
  case "$destination" in refs/heads/agent-claims | refs/heads/claude/agent-claims) continue ;; esac
  [ "$local_sha" = "0000000000000000000000000000000000000000" ] && continue
  if [ "$CLAUDE_CODE_REMOTE" = true ] || [ "$MZLAB_CLOUD" = 1 ]; then
    branch=$(git branch --show-current) || exit 1
    if [ "$local_sha" != "$(git rev-parse HEAD)" ] || [ "$destination" != "refs/heads/$branch" ]; then
      echo "Cloud workers must push the checked-out head to its assigned branch." >&2
      exit 1
    fi
  fi
  remote="$remote_sha"
done
[ -n "$remote" ] || exit 0
cd "$root" || exit 0
[ -n "$remote" ] && [ -f tools/ci_attesa.py ] && python3 tools/ci_attesa.py "$remote" </dev/null
exec python3 tools/pre_pr.py --fast
