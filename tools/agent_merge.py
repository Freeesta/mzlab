"""Admit one reviewed head at a time, in explicit dependency order.
Read-only by default. Never discover candidates from the repository's open PRs.
"""
import argparse
import json
import re
import subprocess

REPO = "mzCommons/mzlab"
QUERY = """
query($number:Int!) {
  repository(owner:"mzCommons", name:"mzlab") {
    pullRequest(number:$number) {
      state baseRefName headRefOid headRepository { nameWithOwner }
      isDraft mergeable mergeStateStatus reviewDecision autoMergeRequest { enabledAt }
      reviewThreads(first:100) { pageInfo { hasNextPage } nodes { isResolved } }
      commits(last:1) { nodes { commit { oid statusCheckRollup {
        contexts(first:100) { pageInfo { hasNextPage } nodes {
          ... on CheckRun { name status conclusion checkSuite { app { databaseId } } }
          ... on StatusContext { context state }
        } }
      } } } }
    }
  }
}
"""


def candidate(value):
    if not re.fullmatch(r"[1-9][0-9]*:[a-f0-9]{40}", value):
        raise argparse.ArgumentTypeError("Use NUMBER:FULL_REVIEWED_HEAD_SHA")
    number, sha = value.split(":")
    return int(number), sha


def read(number):
    raw = subprocess.check_output(["gh", "api", "graphql", "-f", "query=" + QUERY, "-F", f"number={number}"])
    return json.loads(raw)["data"]["repository"]["pullRequest"]


def decision(pr, sha):
    if pr["baseRefName"] != "main" or pr["headRefOid"] != sha:
        return "unexpected target or head"
    if pr["state"] == "MERGED":
        return "merged"
    if pr["state"] != "OPEN" or pr["isDraft"] or (pr["headRepository"] or {}).get("nameWithOwner") != REPO:
        return "not a ready repository PR"
    if pr["mergeStateStatus"] == "BEHIND":
        return "behind main: verify whether GitHub requires an update"
    if pr["autoMergeRequest"]:
        return "already admitted"
    if pr["mergeable"] != "MERGEABLE" or pr["mergeStateStatus"] in ("DIRTY", "UNKNOWN", "DRAFT"):
        return "mergeability pending or conflict"
    if pr["reviewDecision"] in ("CHANGES_REQUESTED", "REVIEW_REQUIRED"):
        return "review pending"
    threads = pr["reviewThreads"]
    if threads["pageInfo"]["hasNextPage"] or any(not t["isResolved"] for t in threads["nodes"]):
        return "check review threads"
    head = pr["commits"]["nodes"][0]["commit"]
    if head["oid"] != sha or not head["statusCheckRollup"]:
        return "checks unavailable"
    checks = head["statusCheckRollup"]["contexts"]
    if checks["pageInfo"]["hasNextPage"]:
        return "check list incomplete"
    rabbit = False
    for item in checks["nodes"]:
        name = item.get("name") or item.get("context")
        result = item.get("conclusion") or item.get("state") or item.get("status")
        if result not in {"SUCCESS", "SKIPPED", "NEUTRAL", "QUEUED", "IN_PROGRESS", "PENDING", "WAITING", "REQUESTED"}:
            return f"check {name} is {result}"
        if name == "CodeRabbit":
            app = (item.get("checkSuite") or {}).get("app") or {}
            if app.get("databaseId") != 347564:
                return "verify CodeRabbit publisher"
            if result != "SUCCESS":
                return "CodeRabbit pending"
            rabbit = True
    return "admit" if rabbit else "CodeRabbit unavailable"


def advance(entries, apply):
    for number, sha in entries:
        state = decision(read(number), sha)
        print(f"#{number} {sha[:8]} {state}")
        if state == "merged":
            continue
        if apply and state == "admit":
            subprocess.run(["gh", "pr", "merge", str(number), "--repo", REPO,
                            "--auto", "--squash", "--match-head-commit", sha], check=True)
        return


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("heads", nargs="+", type=candidate)
    parser.add_argument("--apply", action="store_true", help="Request auto-merge for the first eligible head")
    args = parser.parse_args()
    advance(args.heads, args.apply)
