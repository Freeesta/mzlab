# Parallel development

One coordinator owns the task list. Use one branch and isolated checkout per worker. Run these commands on the coordinator machine with authenticated GitHub CLI. They never write to GitHub.

1. Run `python3 tools/pr_queue.py report` to see shared files on all open PRs, including drafts and PRs targeting feature branches. Check readiness separately with `python3 tools/state_pr.py`. A shared file may merge cleanly.
2. Before assigning a worker, run `python3 tools/pr_queue.py claim TASK path/to/file path/to/directory --hours 4`. Use a unique task ID and literal repository paths including generated outputs. An overlap with an open PR or live claim stops the assignment. Choose another task or wait. Keep a single owner for shared registries, snapshots and indexes.
3. Give the worker its task ID, allowed paths and targeted tests. Ask it to stop before expanding scope. Before expiry run `python3 tools/pr_queue.py renew TASK --hours 4`. This extends a live reservation atomically. If renewal fails, pause the worker and check the existing lease.
   Keep the claim through review, including for drafts and PRs targeting other branches. Before expiry run `python3 tools/pr_queue.py renew TASK --hold-on-overlap` when an open PR covers any claimed path. Check every reported overlap. The assigned worker may continue review edits within the claim if only its own PR overlaps. For another PR, pause edits until the coordinator resolves ownership.
   Check live leases with `python3 tools/pr_queue.py list`. Release with `python3 tools/pr_queue.py release TASK` after the worker stops and all work is merged into main or discarded. If the lease expires, stop edits. Check for other owners and PRs before assigning work again. An expired claim cannot be renewed.
4. Prioritize green prerequisites, then ready PRs that free the most work. Verify the latest head, checks and review discussions before enabling GitHub auto-merge. Recheck dependent work after merge. Workers never merge.
5. Use `python3 tools/pr_queue.py stats` on demand for the latest 100 PRs and 100 PR workflow runs.

The default SQLite file is in the common Git directory shared by worktrees. Independent clones have separate databases. Keep claims on one coordinator, including for remote workers. Use `--db PATH` before the command to select a persistent local file. Claims are advisory. GitHub reads are snapshots. A later push, an expired lease or a worker outside this process can introduce new overlaps.

## Batch assignment
Put a local JSON object like `{"read":["src/raw"],"export":["src/raw/out"],"labels":["lang"]}` in a file outside the repository. Run `python3 tools/pr_queue.py dispatch /tmp/jobs.json A B` with idle worker IDs. In one transaction it reserves compatible jobs in input order and prints assignments and wait reasons. Here A gets read, B gets labels and export waits. The coordinator starts only the assigned workers. Recover active assignments with `list` after interrupted output. Verify actual worker state separately. The tool spends no model tokens and launches no processes for workers.
