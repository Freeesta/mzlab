"""Writes llms.txt (the llmstxt.org layout) from CITATION.cff, so the summary cannot drift from the citation file.
`python3 tools/llms_txt.py` rewrites it, `--check` fails when the file on disk differs. build_site.py copies it to the site root."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "llms.txt"
BLOB = "https://github.com/mzCommons/mzlab/blob/main/"
LINKS = [
    ("README", "README.md", "What mzLab does, how to open it, and what each tab is for."),
    ("Reader coverage", "docs/reader-coverage.md", "Which vendor and open formats it reads, and how well each is tested."),
    ("Use with Claude", "docs/use-with-claude.md", "Running mzLab from an AI assistant."),
    ("Command line for agents", "docs/agenti/cli-agenti.md", "The `mzlab-cli` commands, JSON output and exit codes."),
    ("Citation", "CITATION.cff", "How to cite mzLab, with the DOI."),
]


def field(text: str, key: str) -> str:
    m = re.search(rf'^{key}:\s*"(.*)"', text, re.M)
    if not m:
        raise SystemExit(f"CITATION.cff has no {key}")
    return m.group(1)


def render() -> str:
    cff = (ROOT / "CITATION.cff").read_text(encoding="utf-8")
    abstract = field(cff, "abstract")
    first_two = " ".join(re.split(r"(?<=\.)\s+", abstract)[:2])
    doi, url = field(cff, "doi"), field(cff, "url")
    lines = ["# mzLab", "", f"> {first_two}", "", f"Web app: {url}", f"Website, download and community pages: {url}about/", ""]
    lines += ["## Documents", ""] + [f"- [{name}]({BLOB}{path}): {note}" for name, path, note in LINKS]
    lines += ["", "## Cite", "", f"Concept DOI (all versions): https://doi.org/{doi}", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    text = render()
    if "--check" in argv:
        if not OUT.is_file() or OUT.read_text(encoding="utf-8") != text:
            print("llms.txt is out of date: run python3 tools/llms_txt.py", file=sys.stderr)
            return 1
        return 0
    OUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
