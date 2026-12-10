"""tools/store_msix.py: the Store manifest is valid XML with the right identity, an X.Y.Z.0 version, the full-trust entry, the `mzlab`
command alias and every file type of tauri.conf.json; the layout holds the exe and the three tiles."""

import json
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import store_msix  # noqa: E402

NS = {
    "m": "http://schemas.microsoft.com/appx/manifest/foundation/windows10",
    "uap": "http://schemas.microsoft.com/appx/manifest/uap/windows10",
    "uap3": "http://schemas.microsoft.com/appx/manifest/uap/windows10/3",
    "desktop": "http://schemas.microsoft.com/appx/manifest/desktop/windows10",
    "rescap": "http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities",
}
CONF = json.loads(store_msix.CONF.read_text(encoding="utf-8"))


def test_version_is_store_shaped():
    assert store_msix.store_version("9.8.7") == "9.8.7.0"
    assert store_msix.store_version("12.34.5") == "12.34.5.0"
    for bad in ("1.0", "9.8.7-rc1", "v9.8.7", "9.8.70000"):
        with pytest.raises(ValueError):
            store_msix.store_version(bad)


def test_manifest_identity_entry_alias_and_file_types():
    text = store_msix.manifest(CONF, "3.4.5", "Pub.mzLab", "CN=ABC-123", "Some Lab & Co", "mzLab")
    root = ET.fromstring(text)
    ident = root.find("m:Identity", NS)
    assert ident.get("Name") == "Pub.mzLab" and ident.get("Publisher") == "CN=ABC-123"
    assert ident.get("Version") == "3.4.5.0" and ident.get("ProcessorArchitecture") == "x64"
    assert root.find("m:Properties/m:PublisherDisplayName", NS).text == "Some Lab & Co"
    app = root.find("m:Applications/m:Application", NS)
    assert app.get("Executable") == "mzlab.exe" and app.get("EntryPoint") == "Windows.FullTrustApplication"
    assert root.find("m:Capabilities/rescap:Capability", NS).get("Name") == "runFullTrust"
    alias = app.find(".//uap3:AppExecutionAlias/desktop:ExecutionAlias", NS)
    assert alias.get("Alias") == "mzlab.exe"
    names, exts = [], set()
    for fta in app.findall(".//uap:FileTypeAssociation", NS):
        names.append(fta.get("Name"))
        exts |= {t.text for t in fta.findall("uap:SupportedFileTypes/uap:FileType", NS)}
    assert all(n and n.isalnum() and n == n.lower() for n in names) and len(names) == len(set(names))
    want = {"." + e.lower() for fa in CONF["bundle"]["fileAssociations"] for e in fa["ext"]}
    assert exts == want


def test_layout_has_exe_manifest_and_tiles(tmp_path):
    exe = tmp_path / "mzlab.exe"
    exe.write_bytes(b"MZ fake")
    assert store_msix.main(["--exe", str(exe), "--out", str(tmp_path / "out"), "--version", "1.2.3", "--no-pack"]) == 0
    lay = tmp_path / "out" / "layout"
    assert (lay / "mzlab.exe").read_bytes() == b"MZ fake"
    assert sorted(p.name for p in (lay / "Assets").iterdir()) == ["Square150x150Logo.png", "Square44x44Logo.png", "StoreLogo.png"]
    root = ET.fromstring((lay / "AppxManifest.xml").read_bytes())
    assert root.find("m:Identity", NS).get("Name") == store_msix.PLACEHOLDER_NAME
    assert root.find("m:Properties/m:Logo", NS).text == "Assets\\StoreLogo.png"
