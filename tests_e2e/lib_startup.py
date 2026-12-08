"""Start-up packs in the e2e tests (tools/startup_packs.py, docs/agenti/startup.md): the built site also sends its start-up scripts in
packs, and a script the loader took from a pack is never asked for as a file."""
import re

PACK = re.compile(r"/static/startup-pack-[0-9a-f]{16}\.json$")


def scripts_as_files(target):
    """The start-up scripts of this page or context as single files, for a test that answers one of them itself (`route`). An empty pack
    names no script, so the loader reads every one as a file. The context must be without the service worker, which answers past a route."""
    target.route(PACK, lambda r: r.fulfill(status=200, content_type="application/json", body="[]"))
