"""Public status signals between two clouds. Run at start, resume or before push.

    python3 tools/agent_mail.py codex request codex-4818-1 4818
    python3 tools/agent_mail.py claude
    python3 tools/agent_mail.py claude ack codex-4818-1
    python3 tools/agent_mail.py codex status codex-4818-1

Only use public GitHub numbers and optional full commit hashes. Each sender
owns one orphan branch. Roles are conventions, not authenticated identities.
Confirm claims, PRs and checks independently. An ack means read, never approval.
No polling, automatic actions or expiry. At capacity hand off via issue bodies
and reconcile with the coordinator before archiving the pilot branches.
"""
import argparse
import json
import re
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROLES = ("codex", "claude")
EVENTS = ("ready", "blocked", "request", "review", "assigned", "done")
REFS = {r: f"refs/heads/{r}/status-mail-v1" for r in ROLES}
LIMIT = 64  # Per sender, plus room for all peer receipts.
MAX_BYTES = 16384


def git(*args, data=None):
    return subprocess.check_output(["git", *args], cwd=ROOT, input=data, text=True, timeout=30).strip()


def check_origin():
    for flags in [(), ("--push",)]:
        url = git("remote", "get-url", *flags, "--all", "origin")
        if not re.fullmatch(r"(https://github\.com/|git@github\.com:)freeesta/mzlab(\.git)?", url.lower()):
            raise ValueError("Expected one Freeesta/mzlab origin")


def validate(role, key, kind, number, sha, *, receipt=False):
    if not isinstance(key, str) or not re.fullmatch(role + r"-[1-9][0-9]{0,9}-[1-9][0-9]{0,8}", key):
        raise ValueError("Use sender-number-sequence, for example codex-4818-1")
    if type(number) is not int or number != int(key.split("-")[1]) or kind not in (("ack",) if receipt else EVENTS):
        raise ValueError("Invalid event or mismatched GitHub number")
    if not isinstance(sha, str) or not re.fullmatch(r"([0-9a-f]{40})?", sha):
        raise ValueError("Use a full commit SHA")


def read_box(head, role, peer):
    if not head:
        return {}
    if not re.fullmatch(r"100644 blob [a-f0-9]{40}\tmail[.]json", git("ls-tree", head)):
        raise ValueError("Unexpected mail tree")
    obj = head + ":mail.json"
    if int(git("cat-file", "-s", obj)) > MAX_BYTES:
        raise ValueError("Unexpected mail object")
    box = json.loads(git("show", obj))
    if not isinstance(box, dict) or len(box) > 2 * LIMIT:
        raise ValueError("Invalid mailbox")
    for key, event in box.items():
        if not isinstance(event, list) or len(event) != 4 or type(event[0]) is not int:
            raise ValueError("Invalid mail record")
        _, kind, number, sha = event
        if kind == "ack":
            validate(peer, key, kind, number, sha, receipt=True)
        else:
            validate(role, key, kind, number, sha)
    receipts = sum(event[1] == "ack" for event in box.values())
    if max(receipts, len(box) - receipts) > LIMIT:
        raise ValueError("Invalid mailbox capacity")
    return box


def snapshot(role, peer):
    refs = {}
    for line in git("ls-remote", "--refs", "origin", *REFS.values()).splitlines():
        sha, ref = line.split()
        refs[ref] = sha
    if refs:
        git("fetch", "-q", "--no-tags", "--no-write-fetch-head", "origin", *refs.values())
    head = refs.get(REFS[role])
    return head, read_box(head, role, peer), read_box(refs.get(REFS[peer]), peer, role)


def publish(role, head, box):
    payload = json.dumps(box, sort_keys=True, separators=(",", ":")) + "\n"
    if len(payload) > MAX_BYTES:
        raise ValueError("Mailbox too large")
    blob = git("hash-object", "-w", "--stdin", data=payload)
    tree = git("mktree", data=f"100644 blob {blob}\tmail.json\n")
    parent = ["-p", head] if head else []
    commit = git("commit-tree", tree, *parent, "-m", "Record public agent status")
    try:
        git("push", "-q", "origin", commit + ":" + REFS[role])
    except subprocess.CalledProcessError:
        current = git("ls-remote", "--refs", "origin", REFS[role]).split()
        if not current or current[0] == head:
            raise
        return False
    return True


def exchange(role, kind=None, key=None, number=None, sha=""):
    peer = next(r for r in ROLES if r != role)
    for _ in range(4):
        head, ours, theirs = snapshot(role, peer)
        if not kind:
            return {k: v for k, v in theirs.items()
                    if v[1] != "ack" and ours.get(k, [])[1:] != ["ack", *v[2:]]}
        if kind == "status":
            if key not in ours or ours[key][1] == "ack":
                raise ValueError("Unknown sent message")
            return "acknowledged" if theirs.get(key, [])[1:] == ["ack", *ours[key][2:]] else "pending"
        if not git("branch", "--show-current").startswith(role + "/"):
            raise ValueError("Use your assigned branch prefix")
        if kind == "ack":
            if key not in theirs or theirs[key][1] == "ack":
                raise ValueError("Unknown incoming message")
            number, sha = theirs[key][2:]
        else:
            validate(role, key, kind, number, sha)
        if key in ours:
            if ours[key][1:] != [kind, number, sha]:
                raise ValueError("Key already used for a different message")
            return "unchanged"
        if sum((v[1] == "ack") == (kind == "ack") for v in ours.values()) >= LIMIT:
            raise ValueError("Mailbox full. Use issue handoff")
        ours[key] = [int(time.time()), kind, number, sha]
        if publish(role, head, ours):
            return "sent"
    raise RuntimeError("Concurrent updates. Retry with the same key")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("role", choices=ROLES)
    parser.add_argument("kind", nargs="?", choices=(*EVENTS, "ack", "status"))
    parser.add_argument("key", nargs="?")
    parser.add_argument("number", nargs="?", type=int)
    parser.add_argument("sha", nargs="?", default="")
    args = parser.parse_args()
    if args.kind and not args.key:
        parser.error("Missing key")
    try:
        check_origin()
        result = exchange(**vars(args))
    except (ValueError, RuntimeError, subprocess.SubprocessError) as error:
        parser.error(str(error))
    if result:
        print(json.dumps(result))


if __name__ == "__main__":
    main()
