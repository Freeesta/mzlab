"""tools/updater_manifest.py: latest.json of a release for the desktop app's self-update (names from tools/note_release.py)."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import updater_manifest as um  # noqa: E402


def _dist(tmp: Path, which: list[str]) -> Path:
    for n in which:
        (tmp / (n + ".sig")).write_text(f"sig-of-{n}\n")
    return tmp


def test_every_platform_points_at_its_release_file(tmp_path, capsys):
    v = "1.2.0"
    names = [f"mzLab-{v}-Mac.app.tar.gz", f"mzLab-{v}-Windows.exe", f"mzLab-{v}-Linux.AppImage", f"mzLab-{v}-Windows-ARM64.exe"]
    _dist(tmp_path, names)
    assert um.main(["--tag", "v1.2.0", "--repo", "o/r", "--dist", str(tmp_path)]) == 0
    m = json.loads(capsys.readouterr().out)
    assert m["version"] == v and m["pub_date"].endswith("Z")
    base = "https://github.com/o/r/releases/download/v1.2.0/"
    assert m["platforms"]["darwin-aarch64"] == m["platforms"]["darwin-x86_64"] == {"url": base + names[0], "signature": f"sig-of-{names[0]}"}
    assert m["platforms"]["windows-x86_64"]["url"] == base + names[1]
    assert m["platforms"]["linux-x86_64"]["signature"] == f"sig-of-{names[2]}"
    assert m["platforms"]["windows-aarch64"]["url"] == base + names[3]
    assert sorted(m["platforms"]) == ["darwin-aarch64", "darwin-x86_64", "linux-x86_64", "windows-aarch64", "windows-x86_64"]


def test_no_signature_means_no_manifest(tmp_path):
    assert um.main(["--tag", "v1.2.0", "--repo", "o/r", "--dist", str(tmp_path)]) == 3


def test_some_signatures_missing_is_an_error(tmp_path, capsys):
    _dist(tmp_path, ["mzLab-1.2.0-Windows.exe"])
    assert um.main(["--tag", "v1.2.0", "--repo", "o/r", "--dist", str(tmp_path)]) == 1
    assert "darwin-aarch64" in capsys.readouterr().err


def test_committed_config_has_no_key_and_binds_the_version():
    """The key is added only at build time (desktop.yml); the signature must name the announced version (no replay of an old file)."""
    conf = json.loads((Path(__file__).resolve().parents[1] / "crates/mzlab-desktop/tauri.conf.json").read_text())
    up = conf["plugins"]["updater"]
    assert up["pubkey"] == "" and up["requireSignedVersion"] is True
    # new owner first, old one as fallback until the move (docs/agenti/org-move.md)
    assert up["endpoints"] == [
        "https://github.com/mzCommons/mzlab/releases/latest/download/latest.json",
        "https://github.com/Freeesta/mzlab/releases/latest/download/latest.json",
    ]
    assert "createUpdaterArtifacts" not in conf["bundle"]
