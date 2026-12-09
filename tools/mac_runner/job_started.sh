#!/bin/bash
# Job-started hook of the owner's Mac runner (ACTIONS_RUNNER_HOOK_JOB_STARTED): a non-zero exit fails the job before any step runs.
# The Mac runs only code already on main of Freeesta/mzlab: never a pull request, a fork, a tag or another branch, even if a workflow names its label.
set -u
repo="${GITHUB_REPOSITORY:-}" ref="${GITHUB_REF:-}" event="${GITHUB_EVENT_NAME:-}"
case "$event" in push|schedule|workflow_dispatch) ;; *) echo "mzlab-mac: refused, event '$event' (main only)" >&2; exit 1 ;; esac
[ "$repo" = "Freeesta/mzlab" ] || { echo "mzlab-mac: refused, repository '$repo'" >&2; exit 1; }
[ "$ref" = "refs/heads/main" ] || { echo "mzlab-mac: refused, ref '$ref' (main only)" >&2; exit 1; }
echo "mzlab-mac: $event on $ref of $repo accepted"
