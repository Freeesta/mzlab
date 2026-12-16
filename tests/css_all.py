"""The app style sheets (`app-*.css` and the last one, `app.css`) as one text, in the order index.html links them.
The cascade is that order, so a test that looks for a rule in "the app css" reads them joined in that order."""
import re
from pathlib import Path

WEB = Path(__file__).resolve().parent.parent / "mzlab" / "web"
LINK = re.compile(r'<link rel="stylesheet" href="static/(app(?:-[a-z0-9-]+)?\.css)">')


def app_css_names(web: Path = WEB) -> list[str]:
    return LINK.findall((web / "index.html").read_text(encoding="utf-8"))


def app_css(web: Path = WEB) -> str:
    return "".join((web / n).read_text(encoding="utf-8") for n in app_css_names(web))
