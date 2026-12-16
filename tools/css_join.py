"""The built site serves the app style sheet as ONE file: the sources are split by area (`app-<area>.css`, docs/agenti/css-areas.md) so that
chats do not queue on one file, but the first paint counts its render-blocking requests (tests_e2e/e2e_budget_avvio.py), so the build joins the
parts in the order index.html links them into `static/app.css` and links only that. Same bytes, same cascade."""
import re
from pathlib import Path

LINK = re.compile(r'<link rel="stylesheet" href="static/(app(?:-[a-z0-9-]+)?\.css)">')
ONE = '<link rel="stylesheet" href="static/app.css">'


def join_app_css(out: Path) -> int:
    """In the built site `out` (index.html + static/): joins the app parts into static/app.css, removes the others and leaves one link. Returns the number of parts."""
    page = out / "index.html"
    html = page.read_text(encoding="utf-8")
    hits = list(LINK.finditer(html))
    names = [m.group(1) for m in hits]
    assert names and names[-1] == "app.css", names
    # the links are one run (nothing between them): replacing the run keeps the place of the sheet in the cascade
    assert all(hits[i].end() == hits[i + 1].start() for i in range(len(hits) - 1)), "the app style sheet links are not one run"
    static = out / "static"
    joined = "".join((static / n).read_text(encoding="utf-8") for n in names)
    for n in names[:-1]:
        (static / n).unlink()
    (static / "app.css").write_text(joined, encoding="utf-8")
    page.write_text(html[:hits[0].start()] + ONE + html[hits[-1].end():], encoding="utf-8")
    return len(names)
