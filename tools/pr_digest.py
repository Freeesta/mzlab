"""Read-only coordinator report. Run with authenticated gh and Python 3.11+."""
import argparse
from functools import cache
from collections import Counter
from datetime import datetime, timezone
import json
import os
import subprocess

QUERY = """
query($owner:String!, $name:String!, $cursor:String) {
  repository(owner:$owner, name:$name) {
    pullRequests(first:10, after:$cursor, states:OPEN, orderBy:{field:CREATED_AT,direction:ASC}) {
      pageInfo { endCursor hasNextPage }
      nodes {
        number body updatedAt headRefOid baseRefName isDraft mergeable mergeStateStatus reviewDecision
        autoMergeRequest { enabledAt }
        labels(first:50) { nodes { name } pageInfo { hasNextPage } }
        files(first:100) { nodes { path } pageInfo { hasNextPage endCursor } }
        reviewThreads(first:100) { nodes { isResolved } pageInfo { hasNextPage } }
        commits(last:1) { nodes { commit { oid statusCheckRollup {
          state contexts(first:100) {
            pageInfo { hasNextPage }
            nodes {
              ... on CheckRun { name conclusion }
              ... on StatusContext { context state }
            }
          }
        } } } }
      }
    }
  }
}
"""
MORE = """
query($owner:String!, $name:String!, $number:Int!, $cursor:String!) {
  repository(owner:$owner, name:$name) {
    pullRequest(number:$number) {
      headRefOid files(first:100, after:$cursor) { nodes { path } pageInfo { hasNextPage endCursor } }
    }
  }
}
"""


@cache
def repository():
    repo = os.environ.get("GITHUB_REPOSITORY") or subprocess.check_output(["gh", "repo", "view", "--json", "nameWithOwner",
                                    "--jq", ".nameWithOwner"], text=True).strip()
    return repo.split("/")


def github(query, **variables):
    owner, name = repository()
    cmd = ["gh", "api", "graphql", "-f", "query=" + query, "-f", "owner=" + owner, "-f", "name=" + name]
    for key, value in variables.items():
        if value is not None:
            cmd.extend(["-F" if isinstance(value, int) else "-f", f"{key}={value}"])
    return json.loads(subprocess.check_output(cmd))["data"]["repository"]


def load(fetch=github):
    prs = {}
    cursor = None
    while True:
        page = fetch(QUERY, cursor=cursor)["pullRequests"]
        for pr in page["nodes"]:
            number = pr["number"]
            files = pr.pop("files")
            paths = set()
            while files:
                paths.update(f["path"] for f in files["nodes"])
                info = files["pageInfo"]
                if not info["hasNextPage"]:
                    break
                extra = fetch(MORE, number=number, cursor=info["endCursor"])["pullRequest"]
                if not extra or extra["headRefOid"] != pr["headRefOid"]:
                    raise RuntimeError(f"PR #{number} changed while reading files. Retry the report.")
                files = extra["files"]
            pr["paths"] = paths
            prs[number] = pr
        if not page["pageInfo"]["hasNextPage"]:
            return prs
        cursor = page["pageInfo"]["endCursor"]


def signals(pr, now, hours):
    labels = {item["name"] for item in pr["labels"]["nodes"]}
    flags = [label for label in ("state:needs-human", "state:handoff", "risk:high") if label in labels]
    if pr["isDraft"]:
        flags.append("draft")
    if pr["baseRefName"] != "main":
        flags.append("other-base")
    if pr["mergeable"] == "CONFLICTING" or pr["mergeStateStatus"] == "DIRTY":
        flags.append("conflict")
    elif pr["mergeStateStatus"] != "CLEAN":
        flags.append(pr["mergeStateStatus"].lower())
    if pr["reviewDecision"] in ("CHANGES_REQUESTED", "REVIEW_REQUIRED"):
        flags.append(pr["reviewDecision"].lower())
    threads = pr["reviewThreads"]
    count = sum(not t["isResolved"] for t in threads["nodes"])
    if count:
        flags.append(f"threads={count}")
    if threads["pageInfo"]["hasNextPage"] or pr["labels"]["pageInfo"]["hasNextPage"]:
        flags.append("partial-review-data")
    age = now - datetime.fromisoformat(pr["updatedAt"].replace("Z", "+00:00"))
    if age.total_seconds() >= hours * 3600:
        flags.append("idle")
    if pr["autoMergeRequest"]:
        flags.append("auto-merge")
    commits = pr["commits"]["nodes"]
    head = commits[0]["commit"] if commits else {}
    checks = head.get("statusCheckRollup") if head.get("oid") == pr["headRefOid"] else None
    failures = set()
    if checks:
        contexts = checks["contexts"]
        if contexts["pageInfo"]["hasNextPage"]:
            flags.append("partial-checks")
        for item in contexts["nodes"]:
            if (item.get("conclusion") or item.get("state")) in (
                "FAILURE", "ERROR", "TIMED_OUT", "ACTION_REQUIRED", "STARTUP_FAILURE"
            ):
                failures.add(item.get("name") or item["context"])
    return checks["state"] if checks else "UNKNOWN", flags, failures


def literal(value):
    return chr(96) + json.dumps(value, ensure_ascii=True).replace(chr(96), r"\u0060") + chr(96)


def report(prs, now, hours=24):
    counts = Counter(path for pr in prs.values() for path in pr["paths"])
    rows = []
    failed = {}
    for number, pr in prs.items():
        ci, flags, failures = signals(pr, now, hours)
        for name in failures:
            failed.setdefault(name, []).append(number)
        shared = sum(counts[path] > 1 for path in pr["paths"])
        attention = ci in ("FAILURE", "ERROR") or any(f in flags for f in (
            "state:needs-human", "state:handoff", "risk:high", "conflict", "changes_requested"))
        line = f"| #{number} | {pr['headRefOid'][:10]} | {ci} | {shared} | {', '.join(flags) or '-'} |"
        rows.append((not attention, number, line))
    yield f"## {len(prs)} open PRs"
    yield f"Idle means no PR update for {hours}h. Shared files indicate overlap only. CI is the head rollup."
    yield ""
    yield "| PR | Head | CI | Shared files | Signals |"
    yield "|---|---|---|---|---|"
    for _, _, line in sorted(rows):
        yield line
    if failed:
        yield ""
        yield "### Failed checks by name (shared names do not prove a shared cause)"
        for name, numbers in sorted(failed.items(), key=lambda item: (-len(item[1]), item[0])):
            yield f"- {literal(name)} ({len(numbers)}) " + " ".join(f"#{k}" for k in sorted(numbers))
    if any(n > 1 for n in counts.values()):
        yield ""
        yield "### Most shared paths"
        for path, n in sorted(counts.items(), key=lambda item: (-item[1], item[0]))[:10]:
            if n > 1:
                numbers = sorted(k for k, pr in prs.items() if path in pr["paths"])
                yield f"- {literal(path)} " + " ".join(f"#{k}" for k in numbers)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--idle-hours", type=int, default=24)
    args = parser.parse_args()
    if args.idle_hours < 1:
        parser.error("--idle-hours must be positive")
    import queue_status
    prs = load()
    print("\n".join(report(prs, datetime.now(timezone.utc), args.idle_hours)))
    merged = github(queue_status.MERGED)["pullRequests"]["nodes"]
    print("\n".join(queue_status.summary(queue_status.queue(github), prs.values(), merged)))
