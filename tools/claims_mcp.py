"""Stdio MCP server for the agent claims ledger. It wraps `tools/cloud_claims.py` (same rules, same JSON keys), so any MCP client can
see and update claims without a shell. Tools: claims_list, claims_status, claims_renew, claims_note, claims_handoff, claims_accept.
Reserve, release and prune stay coordinator-only on the CLI. Standard library only. Run: `python3 tools/claims_mcp.py`."""
import json
import subprocess
import sys
from pathlib import Path

CLAIMS = Path(__file__).with_name("cloud_claims.py")
PROTOCOL = "2025-06-18"


def _schema(**props):
    return {"type": "object", "properties": {k: {"type": "string", "description": d} for k, d in props.items()}, "required": [k for k in props if k in REQUIRED_ARGS]}


REQUIRED_ARGS = {"task", "text", "owner", "to"}
OPTIONAL_TASK = {"claims_renew"}  # no task = worker heartbeat on the current branch
# name -> (description, CLI action, argument names in CLI order, input schema)
TOOLS = {
    "claims_list": ("List every claim with owner, branch, state, paths, age, stale flag, notes and handoff target.", "list", [], _schema()),
    "claims_status": ("Slots in use and free, expired claims and claims per owner.", "status", [], _schema()),
    "claims_renew": ("Renew a lease. Without task: heartbeat of the claim on the current branch, from the clone that started it. With task: coordinator renewal.",
                     "renew", ["task"], _schema(task="Task ID (coordinator only)")),
    "claims_note": ("Leave a short single-line note (max 280 characters, no secrets or real data) for whoever continues the task.", "note", ["task", "text"],
                    _schema(task="Task ID", text="The note", owner="Who writes it")),
    "claims_handoff": ("Offer a claim to another owner. Only the current owner can offer.", "handoff", ["task"],
                       _schema(task="Task ID", owner="Current owner", to="Owner that may accept")),
    "claims_accept": ("Accept a claim offered to you. Pass the branch you reviewed to refuse a replaced claim.", "accept", ["task"],
                      _schema(task="Task ID", owner="The accepting owner", branch="Branch you reviewed")),
}


def call(name, args):
    """Run one tool. Returns (text, is_error)."""
    if name not in TOOLS:
        return f"Unknown tool: {name}", True
    _, action, positional, schema = TOOLS[name]
    if any(isinstance(v, str) and "\x00" in v for v in args.values()):
        return "Arguments cannot contain NUL characters", True  # nothing ran
    for key in schema["required"]:
        if key == "task" and name in OPTIONAL_TASK:
            continue
        if not isinstance(args.get(key), str) or not args[key].strip():
            return f"Missing argument: {key}", True
    flags = []
    for flag in ("owner", "to", "branch"):
        if action != "renew" and isinstance(args.get(flag), str) and flag in schema["properties"]:
            flags += [f"--{flag}", args[flag]]
    if action in ("list", "status"):
        flags.append("--json")
    # After "--" every value is a plain argument, so a note that starts with "-" is not read as an option.
    values = [args["task"], args["text"]] if action == "note" else [str(args[k]) for k in positional if args.get(k)]
    cmd = [sys.executable, str(CLAIMS), *flags, "--", action, *values]
    try:
        run = subprocess.run(cmd, capture_output=True, text=True, timeout=120)
    except (subprocess.TimeoutExpired, OSError) as e:
        # A write may have landed before the reply was lost: say so, and let the caller read `claims_list` before retrying.
        return f"Outcome unknown ({type(e).__name__}); check claims_list before retrying", True
    if run.returncode:
        return (run.stderr.strip() or run.stdout.strip() or f"exit {run.returncode}"), True
    return run.stdout.strip() or "ok", False


def handle(msg):
    """The JSON-RPC answer for one request, or None for a notification."""
    method, ident = msg.get("method"), msg.get("id")
    if ident is None:
        return None
    ok = lambda result: {"jsonrpc": "2.0", "id": ident, "result": result}
    if method == "initialize":
        return ok({"protocolVersion": PROTOCOL, "capabilities": {"tools": {}}, "serverInfo": {"name": "mzlab-claims", "version": "1"}})
    if method == "ping":
        return ok({})
    if method == "tools/list":
        return ok({"tools": [{"name": n, "description": d, "inputSchema": s} for n, (d, _, _, s) in TOOLS.items()]})
    if method == "tools/call":
        params = msg.get("params") or {}
        args = params.get("arguments") or {} if isinstance(params, dict) else None
        if not isinstance(params, dict) or not isinstance(params.get("name"), str) or not isinstance(args, dict):
            return {"jsonrpc": "2.0", "id": ident, "error": {"code": -32602, "message": "Invalid params: name must be a string, arguments an object"}}
        text, bad = call(params["name"], args)
        return ok({"content": [{"type": "text", "text": text}], "isError": bad})
    return {"jsonrpc": "2.0", "id": ident, "error": {"code": -32601, "message": f"Method not found: {method}"}}


def main():
    for line in sys.stdin:  # one JSON-RPC message per line; stdout carries only answers
        try:
            msg = json.loads(line)
        except ValueError:
            continue
        reply = handle(msg) if isinstance(msg, dict) else None
        if reply:
            print(json.dumps(reply), flush=True)


if __name__ == "__main__":
    main()
