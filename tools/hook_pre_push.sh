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
  head_sha="$local_sha"
done
[ -n "$remote" ] || exit 0
cd "$root" || exit 0
# git hands GIT_DIR of the worktree to a hook: a `git init` in a temporary folder of a test would re-initialise it and set core.bare = true (GIT-BARE-FLIP)
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_PREFIX GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE
# a merge of main that main did not need is refused (tools/controlla_fondi.py; MZLAB_MAIN_MERGE_OK=1 lets it through)
[ -f tools/controlla_fondi.py ] && { python3 tools/controlla_fondi.py "$remote" "$head_sha" </dev/null || exit 1; }
[ -n "$remote" ] && [ -f tools/ci_attesa.py ] && python3 tools/ci_attesa.py "$remote" </dev/null
exec python3 tools/pre_pr.py --fast
