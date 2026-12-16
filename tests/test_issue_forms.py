"""Issue and discussion forms (.github/): each parses, names only labels of tools/issue_labels.py, and the «Offer a file» form asks for
the whole declaration (rights, no personal data, no NDA, CC0 understood, legal notes read) with every box required. The links that open
it (site: diagnosi.js, CLI: error_text.rs) name a form that exists."""
import re
import sys
from pathlib import Path

import pytest
import yaml
ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import issue_labels  # noqa: E402

FORMS = sorted((ROOT / ".github/ISSUE_TEMPLATE").glob("*.yml")) + sorted((ROOT / ".github/DISCUSSION_TEMPLATE").glob("*.yml"))


@pytest.mark.parametrize("path", FORMS, ids=lambda p: p.name)
def test_form_parses_and_labels_are_known(path):
    d = yaml.safe_load(path.read_text(encoding="utf-8"))
    assert isinstance(d, dict)
    if path.name == "config.yml":
        assert d["blank_issues_enabled"] is False
        return
    assert set(d.get("labels") or []) <= set(issue_labels.LABELS), path.name
    ids = [b["id"] for b in d["body"] if "id" in b]
    assert len(ids) == len(set(ids)), path.name


def test_offer_form_asks_little_and_one_declaration():
    d = yaml.safe_load((ROOT / ".github/ISSUE_TEMPLATE/file-offer.yml").read_text(encoding="utf-8"))
    body = {b.get("id"): b for b in d["body"]}
    assert "becomes public" in d["body"][0]["attributes"]["value"]
    required = {i for i, b in body.items() if b.get("validations", {}).get("required")}
    assert required == {"instrument", "file"}, required
    assert body["file"]["type"] == "textarea" and "licence" not in body
    boxes = body["consent"]["attributes"]["options"]
    assert len(boxes) == 1 and boxes[0]["required"]
    for word in ("share", "personal data", "CC0"):
        assert word in boxes[0]["label"], word
    assert not body["credit"].get("validations", {}).get("required")
    # the fields the «Donate this file» link fills
    assert {"format", "message"} <= set(body)
    # the file (attached or as a link) is required and the box says the file is public; no private option in the public form
    assert "link" in body["file"]["attributes"]["description"] and "25 MB" in body["file"]["attributes"]["description"]
    assert "public" in boxes[0]["label"]


def test_links_name_the_offer_form():
    form = "template=file-offer.yml"
    assert form in (ROOT / "mzlab/web/diagnosi.js").read_text(encoding="utf-8")
    assert form in (ROOT / "crates/mzlab-cli/src/error_text.rs").read_text(encoding="utf-8")
    for p in ("docs/users/send-files.md", "LEGAL.md"):
        assert (ROOT / p).is_file()
    assert re.search(r"^## Files you share$", (ROOT / "LEGAL.md").read_text(encoding="utf-8"), re.M)


def test_site_and_cli_offer_for_the_same_errors():
    js = re.search(r"OFFER_KEYS: \[([^\]]*)\]", (ROOT / "mzlab/web/diagnosi.js").read_text(encoding="utf-8")).group(1)
    rs = re.search(r"const OFFER_KEYS: \[&str; \d+\] = \[([^\]]*)\]", (ROOT / "crates/mzlab-cli/src/error_text.rs").read_text(encoding="utf-8")).group(1)
    keys = lambda t: re.findall(r'"([^"]+)"', t)  # noqa: E731
    assert keys(js) == keys(rs) and len(keys(js)) >= 10
