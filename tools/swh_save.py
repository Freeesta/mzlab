#!/usr/bin/env python3
"""Asks Software Heritage to archive the repository ("Save code now"), so a release gets a SWHID beside its Zenodo DOI.

Anonymous POST to https://archive.softwareheritage.org/api/1/origin/save/git/url/<repo URL>/ with retries and backoff on network errors,
5xx and 429. Run by the `swh` job at the end of release.yml (and by hand). Standard library only.

    python3 tools/swh_save.py [--url URL] [--json] [--dry-run] [--tries N]
Exit 0 accepted (or pending: Software Heritage queues it), 1 usage, 4 network (no answer after the retries), 6 refused (rejected or 4xx).
--json prints {"status", "request_id", "task_status", "url", "http"} on stdout; progress goes to stderr.
"""
from __future__ import annotations

import argparse
import json
import sys
import time
import urllib.error
import urllib.request

REPO = "https://github.com/mzCommons/mzlab"
API = "https://archive.softwareheritage.org/api/1/origin/save/git/url/{}/"
EXIT_OK, EXIT_USAGE, EXIT_NET, EXIT_REFUSED = 0, 1, 4, 6


def save_url(repo: str) -> str:
    return API.format(repo.rstrip("/"))


def post(url: str, timeout: float = 30.0) -> tuple[int, dict]:
    """HTTP status and JSON body of one POST; an HTTP error is an answer too (status, body)."""
    req = urllib.request.Request(url, method="POST", data=b"", headers={"Accept": "application/json", "User-Agent": "mzlab-release-swh"})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            return r.status, json.loads(r.read() or b"{}")
    except urllib.error.HTTPError as e:
        try:
            body = json.loads(e.read() or b"{}")
        except ValueError:
            body = {}
        return e.code, body if isinstance(body, dict) else {}


def save(repo: str, tries: int = 4, wait: float = 15.0, send=post, sleep=time.sleep, log=lambda s: print(s, file=sys.stderr)) -> tuple[int, dict]:
    """(exit code, result) after up to `tries` POSTs; the wait doubles after each retryable failure."""
    url, last = save_url(repo), "no attempt"
    for i in range(tries):
        try:
            code, body = send(url)
        except (urllib.error.URLError, OSError, ValueError) as e:
            code, body, last = 0, {}, f"network: {e}"
        if 200 <= code < 300:
            st = str(body.get("save_request_status", ""))
            out = {"status": st or "unknown", "request_id": body.get("id"), "task_status": body.get("save_task_status"), "url": url, "http": code}
            return (EXIT_REFUSED if st == "rejected" else EXIT_OK), out
        if code and code != 429 and code < 500:
            reason = body.get("reason") or body.get("error") or f"HTTP {code}"
            return EXIT_REFUSED, {"status": "refused", "request_id": None, "task_status": None, "url": url, "http": code, "reason": str(reason)[:300]}
        if code:
            last = f"HTTP {code}"
        if i + 1 < tries:
            log(f"swh_save: {last}, retry {i + 2}/{tries} in {wait:.0f} s")
            sleep(wait)
            wait *= 2
    return EXIT_NET, {"status": "unreachable", "request_id": None, "task_status": None, "url": url, "http": 0, "reason": last}


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--url", default=REPO, help="repository to archive (default: %(default)s)")
    ap.add_argument("--json", action="store_true", help="print the result as JSON on stdout")
    ap.add_argument("--dry-run", action="store_true", help="print the request without sending it")
    ap.add_argument("--tries", type=int, default=4, help="attempts on network errors, 5xx and 429 (default: %(default)s)")
    a = ap.parse_args(argv)
    if not a.url.startswith("https://") or a.tries < 1:
        print("swh_save: --url must be https:// and --tries at least 1", file=sys.stderr)
        return EXIT_USAGE
    if a.dry_run:
        out = {"status": "dry-run", "request_id": None, "task_status": None, "url": save_url(a.url), "http": 0}
        print(json.dumps(out, sort_keys=True) if a.json else "POST " + out["url"])
        return EXIT_OK
    code, out = save(a.url, a.tries)
    print(json.dumps(out, sort_keys=True) if a.json else f"{out['status']} (request {out['request_id']}, task {out['task_status']}) {out['url']}")
    return code


if __name__ == "__main__":
    sys.exit(main())
