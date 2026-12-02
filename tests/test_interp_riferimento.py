"""The committed RDKit golden of the site classes (tests/golden/interp_sites.json) is current. The Rust side is compared with that golden in every CI run
(crates/mzlab-feat/tests/positions_reference.rs, no RDKit); this live leg needs RDKit and is an allow-listed skip (tests/test_importorskip_guard.py)."""
import json
import sys
from pathlib import Path

import pytest

pytest.importorskip("rdkit")
RAIZ = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(RAIZ / "tools"))
import interp_reference as ref  # noqa: E402


def test_golden_is_current_with_live_rdkit():
    golden = json.loads(ref.GOLDEN.read_text())
    live = json.loads(json.dumps(ref.table()))
    assert golden == live, "regenerate with: python3 tools/interp_reference.py --write"
