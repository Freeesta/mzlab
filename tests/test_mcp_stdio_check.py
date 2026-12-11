"""`tools/mcp_stdio_check.py` on mzlab-cli: the stdio server answers initialize and tools/list with only JSON-RPC on stdout, and the tools are the
`mcp --list-tools --json` ones. desktop.yml runs the same check on the built app (`mzlab cli mcp`, MCP-APP-ENTRY)."""
import sys

from cargo_util import ROOT, cli_bin

sys.path.insert(0, str(ROOT / "tools"))
import mcp_stdio_check  # noqa: E402


def test_the_stdio_server_lists_the_same_tools_as_the_listing(tmp_path):
    problems, n = mcp_stdio_check.check([str(cli_bin())], str(tmp_path))
    assert not problems, problems
    assert n > 50


def test_a_log_line_on_stdout_and_a_missing_answer_are_reported(tmp_path):
    fake = tmp_path / "fake.py"
    fake.write_text("import sys\nprint('{\"tools\": []}' if '--list-tools' in sys.argv else 'starting the server')\n")
    problems, _ = mcp_stdio_check.check([sys.executable, str(fake)], str(tmp_path))
    assert any("not JSON-RPC" in p for p in problems), problems
    assert any("no initialize answer" in p for p in problems), problems
    assert mcp_stdio_check.main(["prog"]) == 2
