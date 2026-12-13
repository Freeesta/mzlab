"""CodeRabbit summaries keep open findings, even when the diff moved."""
from tools.rabbit import digest


def thread():
    root = {"author": {"login": "coderabbitai"}, "url": "link",
            "body": "<!-- tag -->\n**<picture></picture> Major**\n\n**Fix units**\n\nDetails"}
    return {"comments": {"nodes": [root]}, "isResolved": False, "isOutdated": False,
            "path": "scan.rs", "line": 7}


def test_only_open_bot_threads():
    assert digest(thread()) == "Major scan.rs:7 Fix units link"
    assert digest(dict(thread(), isResolved=True)) is None
    other = thread()
    other["comments"]["nodes"][0]["author"] = None
    assert digest(other) is None


def test_outdated_and_unknown_formats_are_visible():
    item = dict(thread(), isOutdated=True, line=None)
    item["comments"]["nodes"][0]["body"] = "x" * 1000
    assert digest(item) == "outdated Review scan.rs:- " + "x" * 180 + " link"
