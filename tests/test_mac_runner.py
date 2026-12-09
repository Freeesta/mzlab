"""The owner's Mac runner (docs/agenti/ci-mac-runner.md): the job-started hook refuses all but main, and only app-main can send a job there."""
from __future__ import annotations

import os
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HOOK = ROOT / "tools/mac_runner/job_started.sh"
DESKTOP = (ROOT / ".github/workflows/desktop.yml").read_text(encoding="utf-8")
WF = ROOT / ".github/workflows"


def hook(event: str, ref: str, repo: str = "Freeesta/mzlab") -> int:
    env = {**os.environ, "GITHUB_EVENT_NAME": event, "GITHUB_REF": ref, "GITHUB_REPOSITORY": repo}
    return subprocess.run(["bash", str(HOOK)], env=env, capture_output=True, text=True).returncode


def test_hook_accepts_main_only():
    for event in ("push", "schedule", "workflow_dispatch"):
        assert hook(event, "refs/heads/main") == 0, event
    for event in ("pull_request", "pull_request_target", "merge_group", "issue_comment", "workflow_run", ""):
        assert hook(event, "refs/heads/main") == 1, event
    assert hook("push", "refs/heads/claude/x") == 1
    assert hook("push", "refs/tags/v1.0.0") == 1
    assert hook("push", "refs/pull/1/merge") == 1
    assert hook("push", "refs/heads/main", "someone/mzlab") == 1


def test_only_app_main_asks_for_the_mac():
    callers = [p.name for p in WF.glob("*.yml") if "mac_runner: true" in p.read_text(encoding="utf-8")]
    assert callers == ["app-main.yml"]
    # no workflow names the label directly: the plan of desktop.yml is the one place
    assert [p.name for p in WF.glob("*.yml") if "mzlab-mac" in p.read_text(encoding="utf-8")] == ["desktop.yml"]


def test_plan_sends_the_mac_build_there_only_on_main_with_a_fresh_heartbeat():
    plan = DESKTOP.split("  plan:")[1].split("  build:")[0]
    cond = re.search(r'if \[ "\$REF" = refs/heads/main \] && \[ "\$MAC_ALLOWED" = true \] && \[ "\$EVENT" != pull_request \] \\\n\s+&& (.+); then', plan)
    assert cond and "MAC_SEEN" in cond.group(1) and "< 600" in cond.group(1)
    assert "MAC_SEEN: ${{ vars.MZLAB_MAC_SEEN }}" in plan and "MAC_ALLOWED: ${{ inputs.mac_runner }}" in plan
    assert "runs-on: ${{ matrix.runner || matrix.os }}" in DESKTOP
    # the cache key keeps the plain os name, so the Mac and GitHub's runner share one cache
    assert "key: desktop2-${{ matrix.os }}-" in DESKTOP


def test_scripts_parse():
    for f in sorted((ROOT / "tools/mac_runner").glob("*.sh")):
        assert subprocess.run(["bash", "-n", str(f)]).returncode == 0, f.name
