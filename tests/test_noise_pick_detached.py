"""A noise pick armed before an undo must not write to a detached integration (INT-NOISE-HARDEN)."""
from pathlib import Path

SRC = (Path(__file__).resolve().parent.parent / "mzlab/web/eventi.js").read_text(encoding="utf-8")


def test_pick_resolves_target_by_id_at_commit():
    i = SRC.index("if (p._pickNoise && p.type")
    block = SRC[i:i + 900]
    assert "(p.ints || []).find(i => i.id === armed.id)" in block
    assert block.index("if (!it)") < block.index("it.nz = ")
