"""tools/ci_tool.py and the CI rules around it: tools come as pinned release binaries, never from source; the site .wasm go through one cargo setup."""
import hashlib
import io
import json
import re
import sys
import tarfile
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import ci_tool  # noqa: E402

PINS = json.loads((ROOT / "tools" / "ci_tools.json").read_text(encoding="utf-8"))
PLATFORMS = {"linux-x86_64", "macos-aarch64", "macos-x86_64", "windows-x86_64"}
# the only `cargo install` left in a workflow: tools with no pinned archive here, run in rarely used workflows
ALLOWED = {"sbom.yml": ["cargo-cyclonedx"], "twiggy-wasm.yml": ["twiggy"], "desktop.yml": ["tauri-driver"]}   # tauri-driver: no release binary, ~15 s, kept in the cache


def _workflows():
    return sorted((ROOT / ".github" / "workflows").glob("*.yml"))


def _code(text):
    return [row for row in text.splitlines() if not row.lstrip().startswith("#")]


def test_pins_are_complete_and_well_formed():
    for tool, versions in PINS.items():
        for version, plats in versions.items():
            for key, pin in plats.items():
                assert key in PLATFORMS, (tool, key)
                assert re.fullmatch(r"[0-9a-f]{64}", pin["sha256"]), (tool, version, key)
                assert pin["url"].startswith("https://github.com/") and version in pin["url"], (tool, version, key)
    assert set(PINS["wasm-bindgen"][ci_tool.lock_version("wasm-bindgen")]) == PLATFORMS, "wasm-bindgen of Cargo.lock needs an archive for every runner OS: pin the new version (SHA-256 of the release assets)"


def test_workflow_versions_are_pinned():
    for rel, tool in ((".github/workflows/rust.yml", "cargo-machete"), (".github/workflows/desktop.yml", "tauri-cli")):
        got = re.findall(rf"ci_tool\.py {tool} --version \"?([\w.$]+)\"?", (ROOT / rel).read_text(encoding="utf-8"))
        assert got, rel
        text = (ROOT / rel).read_text(encoding="utf-8")
        for v in got:
            v = re.search(r'TAURI_CLI: "([\d.]+)"', text).group(1) if v.startswith("$") else v
            assert v in PINS[tool], f"{rel}: {tool} {v} has no pinned archive in tools/ci_tools.json"


def test_no_cargo_install_in_workflows_outside_the_allow_list():
    bad = []
    for wf in _workflows():
        for row in _code(wf.read_text(encoding="utf-8")):
            m = re.search(r"cargo install (\S+)", row)
            if m and m.group(1) not in ALLOWED.get(wf.name, []):
                bad.append(f"{wf.name}: {row.strip()}")
    assert not bad, f"use tools/ci_tool.py (pinned release binary) instead of compiling: {bad}"


def test_site_modules_are_built_through_cargo_wasm_only():
    """A plain `cargo build --target wasm32-unknown-unknown` next to `tools/cargo_wasm.sh` compiles proc-macro2 and every mzlab-* crate twice in one target/."""
    for rel in ("tools/prepara_sito.py", "tools/build_misura_ci.sh", "tools/build_feat_wasm.sh", "tools/build_lettori_wasm.sh",
                ".github/workflows/pages.yml", ".github/workflows/sito-rust.yml", ".github/workflows/release.yml", ".github/workflows/notte.yml"):
        text = "\n".join(_code((ROOT / rel).read_text(encoding="utf-8")))
        assert not re.search(r"(?<![\w/.-])cargo build [^\n]*wasm32-unknown-unknown", text), rel
        assert not re.search(r'"cargo",\s*"build"[^\n]*wasm32-unknown-unknown', text), rel
    assert "CARGO_WASM" in (ROOT / "tools" / "prepara_sito.py").read_text(encoding="utf-8")


def test_size_build_installs_bindgen_before_first_use():
    steps = _code((ROOT / "tools/build_misura_ci.sh").read_text(encoding="utf-8"))
    install = steps.index("python3 tools/ci_tool.py wasm-bindgen")
    assert install < next(i for i, line in enumerate(steps) if line.lstrip().startswith("wasm-bindgen "))


def _archive(kind):
    buf = io.BytesIO()
    if kind == "zip":
        with zipfile.ZipFile(buf, "w") as z:
            z.writestr("README.md", "x")
            z.writestr("tool-1/mytool", b"binary")
    else:
        with tarfile.open(fileobj=buf, mode="w:gz") as t:
            info = tarfile.TarInfo("tool-1/mytool")
            info.size = 6
            t.addfile(info, io.BytesIO(b"binary"))
    return buf.getvalue()


@pytest.mark.parametrize("kind,url", [("zip", "https://x/a.zip"), ("tgz", "https://x/a.tar.gz")])
def test_extract_takes_the_member_from_any_folder(tmp_path, kind, url):
    ci_tool.extract(_archive(kind), url, "mytool", tmp_path / "bin" / "mytool")
    assert (tmp_path / "bin" / "mytool").read_bytes() == b"binary"


def test_wrong_hash_is_an_error_never_a_fallback(monkeypatch):
    class R(io.BytesIO):
        def __enter__(self):
            return self

        def __exit__(self, *a):
            return False

    monkeypatch.setattr(ci_tool.urllib.request, "urlopen", lambda *a, **k: R(b"data"))
    assert ci_tool.fetch("https://x", hashlib.sha256(b"data").hexdigest()) == b"data"
    with pytest.raises(SystemExit, match="SHA-256 mismatch"):
        ci_tool.fetch("https://x", "0" * 64)
