# Agent workflow

The coordinator takes only the PRs assigned by the owner. Keep a separate list of PR numbers for each coordinator. An overlap report never transfers ownership. Reserve shared paths before dispatch and release them once GitHub shows the changes. Include generated files. For new area guides use a separate index row per guide.

Each worker gets one checkout, one task and its acceptance tests. Report the PR number, exact head, checks and remaining decisions. Read only failed job summaries and the relevant review threads. Fix common causes once. Group related fixes into one push and let incremental review run.

## Merge order

1. Check prerequisites first, then independent green changes. For overlapping branches admit only one at a time. Reconsider the next head after the earlier merge.
2. Run `gh pr view NUMBER --json baseRefName,headRefOid,isDraft,mergeable,reviewDecision` and `gh pr checks NUMBER`. Read outstanding discussions. Require main as base, a ready PR, a reviewed head and no known failures. Defer pending reviews and investigate failures.
3. For an authorized PR use `gh pr merge NUMBER --auto --squash --match-head-commit SHA` with the reviewed SHA. GitHub waits for mandatory checks. Optional jobs and comment resolution may fall outside branch protection. Verify those separately. A new push requires another review. The head match guards the request, not future changes.
4. Confirm the merge before starting dependent tasks. Never bypass checks. Use GitHub notifications instead of repeated polling.

The coordinator orders admission to GitHub auto-merge. Independent PRs can finish in either order. Native GitHub Merge Queue requires repository configuration and workflow support for merge groups.

For a dependency chain run `python3 tools/agent_merge.py NUMBER:SHA NUMBER:SHA` with full reviewed head SHAs in order. The default is a dry run. Add `--apply` to admit the first unmerged head when eligible. A closed or changed prerequisite stops the queue. The coordinator invokes it again on a merge notification. It never schedules itself, discovers unrelated PRs or bypasses required checks. Keep independent chains separate. A pending optional job does not block GitHub auto-merge.

When GitHub refuses a green head because it needs an update, wait for the preceding merge. Refresh only that PR with `gh api -X PUT repos/Freeesta/mzlab/pulls/NUMBER/update-branch -f expected_head_sha=SHA`. Read the new head and review again. Use the same approach for an already admitted PR stalled behind main. Do not refresh every open branch. Coordinate against retargeting as well. GitHub allows a head condition but provides no atomic base name condition on this request.
