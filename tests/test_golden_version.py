"""The e2e golden answers carry the release version as a placeholder, so a version bump needs no new golden data."""
import gzip
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests_e2e"))
import golden_ref  # noqa: E402


def test_every_golden_answer_decodes_to_the_current_version_and_keeps_no_placeholder():
    now = golden_ref._version()
    seen = 0
    for f in sorted((ROOT / "tests" / "golden" / "e2e").glob("*.json.gz")):
        for e in json.loads(gzip.decompress(f.read_bytes())).values():
            raw = json.dumps(golden_ref._dec(e)["j"]) if "b64" not in e["j"] else ""
            assert "@VERSION@" not in raw, f.name
            seen += raw.count(f'"{now}"')
    assert seen >= 13  # e2e_lr 10, e2e_rust, e2e_hr_albero, e2e_hr_mappa
