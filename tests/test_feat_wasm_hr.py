"""A high-resolution profile series is centroided before detection in the .wasm as in the native engine (HR-PROFILE-GUARD): the `.mzfeatf` of every file and
the `series.mzfeat` have the same bytes through Node and natively, with `centroid` auto and off, and the two tables differ. Synthetic Orbitrap-like DDA files
(tools/dati_sintetici.py `hr_dda`, survey scans in profile). Skipped like tests/test_feat_wasm.py, whose builds and helpers it reuses."""
import json
import sys
from pathlib import Path

import pytest
from cargo_util import cli, wasm_leg
from test_feat_wasm import OFF, built, plain  # noqa: F401  (`built` is the module fixture)

ROOT = Path(__file__).resolve().parents[1]
pytestmark, test_the_tools_are_there_in_ci = wasm_leg()


@pytest.fixture(scope="module")
def hr_profile(built):  # noqa: F811
    """Two profile DDA files of tools/dati_sintetici.py, indexed by the CLI: the paths of their `.mzidx`."""
    np = pytest.importorskip("numpy")
    sys.path.insert(0, str(ROOT / "tools"))
    import dati_sintetici as d

    root, _, _ = built

    out = root / "hr_profile"
    out.mkdir(exist_ok=True)
    files = []
    for k in range(2):
        f = out / f"HRP_s{k + 1}.mzML"
        d.hr_dda(f, np.random.default_rng(30 + k), profile=True)
        files.append(str(f))
    listed = json.loads(cli("file", "index", "--cache", str(root / "hr_cache"), *files).stdout)["files"]
    return [str(root / "hr_cache" / f["key"]) for f in listed]


def test_a_high_resolution_profile_series_is_centroided_with_the_same_bytes_native_and_in_node(built, hr_profile):  # noqa: F811
    root, _, pkg = built
    auto, auto_wasm = plain(root, hr_profile, pkg, "hr_auto", "")
    off, off_wasm = plain(root, hr_profile, pkg, "hr_off", OFF)
    for a, b in ((auto, auto_wasm), (off, off_wasm)):
        names = sorted(p.name for p in a.iterdir())
        assert "series.mzfeat" in names
        for f in names:
            assert (a / f).read_bytes() == (b / f).read_bytes(), f
    assert (auto / "series.mzfeat").read_bytes() != (off / "series.mzfeat").read_bytes(), "auto must centroid the profile scans"
