"""Starts an MCP stdio server (`mzlab-cli mcp --root DIR` or the desktop app's `mzlab cli mcp --root DIR`), sends initialize and tools/list, and checks
that stdout holds only JSON-RPC lines and that the tools listed are the ones `... mcp --list-tools --json` prints. Used by desktop.yml on the built app of
every system and by tests/test_mcp_stdio_check.py on mzlab-cli. Standard library only.
Usage: python3 tools/mcp_stdio_check.py PROGRAM [PREFIX_ARGS...] --root DIR   (e.g. `target/desktop/mzlab cli --root work`). Exit 0 ok, 1 mismatch."""
import json
import subprocess
import sys

REQUESTS = [
    {"jsonrpc": "2.0", "id": 1, "method": "initialize",
     "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "mcp_stdio_check", "version": "1"}}},
    {"jsonrpc": "2.0", "method": "notifications/initialized"},
    {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
]


def check(prefix, root):
    """The problems found, empty when the server answers as the listing says."""
    stdin = "".join(json.dumps(r) + "\n" for r in REQUESTS)
    run = subprocess.run([*prefix, "mcp", "--root", root], input=stdin, capture_output=True, text=True, timeout=120)
    problems, answers = [], {}
    for line in run.stdout.splitlines():
        try:
            msg = json.loads(line)
        except ValueError:
            problems.append(f"stdout line that is not JSON-RPC: {line[:120]!r}")
            continue
        if msg.get("jsonrpc") != "2.0":
            problems.append(f"stdout line without jsonrpc 2.0: {line[:120]!r}")
        answers[msg.get("id")] = msg
    if "serverInfo" not in answers.get(1, {}).get("result", {}):
        problems.append(f"no initialize answer (exit {run.returncode}, stderr {run.stderr[-300:]!r})")
    served = answers.get(2, {}).get("result", {}).get("tools")
    listed = json.loads(subprocess.run([*prefix, "mcp", "--list-tools", "--json"], capture_output=True, text=True, timeout=120, check=True).stdout)["tools"]
    if served is None:
        problems.append("no tools/list answer")
    elif served != listed:
        a, b = {t["name"] for t in served}, {t["name"] for t in listed}
        problems.append(f"tools/list differs from --list-tools: only served {sorted(a - b)}, only listed {sorted(b - a)}, {len(served)} vs {len(listed)}")
    return problems, len(served or [])


def main(argv):
    if "--root" not in argv or argv.index("--root") + 1 >= len(argv) or argv.index("--root") == 0:
        print(__doc__.splitlines()[-1], file=sys.stderr)
        return 2
    i = argv.index("--root")
    problems, n = check(argv[:i], argv[i + 1])
    for p in problems:
        print(f"mcp_stdio_check: {p}", file=sys.stderr)
    if not problems:
        print(f"mcp_stdio_check: ok, {n} tools over stdio, the same as --list-tools")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
