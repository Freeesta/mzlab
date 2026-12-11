Read docs/coda/BRIEF.md.

# APP-INSTALL-OFFLINE: install from a USB stick on a computer without internet

**Goal.** A user copies one file per system to a USB stick and installs and runs mzLab on a Windows, macOS or Linux computer that has never been online. The download page says which file to take. The app then works fully offline, with no error about updates.

**Why.** Owner's requirement (9 Dec 2026) after the desktop study (`docs/studies/DESKTOP_UX_STUDY.md`): instrument PCs are kept off the network. Today the Windows NSIS installer uses Tauri's default `downloadBootstrapper`, which downloads the WebView2 runtime when the PC lacks it, so the install fails offline. macOS and Linux were never checked without a network.

**Read first.** `crates/mzlab-desktop/tauri.conf.json` (`bundle`), `.github/workflows/desktop.yml` (matrix `win` / `mac` / `linux`, signing steps) and `release.yml`, `tools/updater_manifest.py` (`latest.json` keeps pointing at the normal installer), `tools/gate_release.py`, `DOWNLOAD.md`, `docs/download-app.md`, `docs/agenti/release.md`, the Tauri page "Windows installer" for the pinned version, `release.rs` and `selfupdate_app.rs` (network calls at start).

**Scope.**
- Windows: a second build step with `--config` setting `bundle.windows.webviewInstallMode.type = "offlineInstaller"` (embeds the runtime, about +127 MB), same binary, asset `mzLab-<version>-windows-offline.exe`, signed like the normal one when signing exists, not in `latest.json`. The normal installer, when it cannot download the runtime, says "use the offline installer" with its name.
- macOS: the `.dmg` needs no runtime; prove on the macOS runner with the network cut (or state untried) that the app starts, opens a synthetic file and that the unsigned first open (right click, Open) needs no network.
- Linux: the AppImage bundles its libraries; list what it still needs from the system (FUSE 2 on recent Ubuntu, `--appimage-extract-and-run` as the way out) and test it in a container with no network and no extra packages. The `.deb` pulls dependencies from the network: the page says to take the AppImage for an offline PC.
- Offline run on all three: with no network, start, file open, conversion and export work; update and release checks stay silent (assert no error box). Libraries and regulatory lists that are downloads say how to bring them on the stick (`import` routes that already exist), in one paragraph of the page.
- `DOWNLOAD.md` and `docs/download-app.md`: a short "No internet on that computer" section, one line per system. Sizes of all assets in the PR body.

**Done means.** `desktop.yml` builds the offline Windows installer and `e2e_smoke.py` passes on it; a Linux step runs the AppImage with the network off; `tools/gate_release.py` knows the new asset; docs updated. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** A portable no-install Windows folder; a fixed WebView2 version (+180 MB, never updated); MSI; Windows 7 and 8.

**Follow-ups.** Closing step of the brief.
