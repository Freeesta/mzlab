"""mzlab/web/ricerca-frammento.js: the parameter row hands over the query with the tolerance and the share written out, any old `tol`/`min` replaced."""
import json
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent


@pytest.mark.skipif(shutil.which("node") is None, reason="node is not installed")
def test_parameter_row_opens_the_query_to_edit():
    r = subprocess.run(["node", str(ROOT / "tests" / "ricerca_frammento_node.js")], capture_output=True, text=True, check=False)
    assert r.returncode == 0, r.stderr[-2000:]
    assert json.loads(r.stdout)["opened"] == ["frag 91.0542 65.0386 tol 10ppm min 7", "frag 91.0542 nl 43.99 tol 10ppm min 7"]
