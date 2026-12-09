Read docs/coda/BRIEF.md.

# APP-WIN-WEBVIEW-OFFLINE: an installer for Windows PCs without internet

**Goal.** If the owner said yes (row note): each release also carries `mzLab-<version>-windows-offline.exe`, which installs on a Windows 10 PC with no internet and no WebView2 runtime. The normal installer stays small and is the one the updater uses.

**Why.** Desktop study (`docs/studies/DESKTOP_UX_STUDY.md`). The NSIS installer uses Tauri's default `downloadBootstrapper`: when the PC has no WebView2 runtime it downloads it, so on an instrument PC kept off the network the install fails. Tauri's `offlineInstaller` mode embeds the runtime installer and adds about 127 MB. A second, larger download on the release page is the owner's choice.

**Read first.** `crates/mzlab-desktop/tauri.conf.json` (`bundle`, no `windows` section today), `.github/workflows/desktop.yml` (the `win` matrix entry, `--bundles nsis`, signing steps) and `release.yml`, `tools/updater_manifest.py` (`latest.json` must keep pointing at the normal installer), `DOWNLOAD.md`, `docs/download-app.md`, `docs/agenti/release.md`, the Tauri page "Windows installer" for the pinned version.

**Scope.**
- A second Windows build step with `--config` setting `bundle.windows.webviewInstallMode.type = "offlineInstaller"`, same binary, renamed asset; it is signed like the normal one when signing exists; it is not in `latest.json`.
- The normal installer: check what the user sees today with no internet and no runtime (a Windows runner with the runtime removed if possible; else stated untried) and make the failure say "use the offline installer" with the link.
- `DOWNLOAD.md` and the download page explain in one line who needs the offline file. The release gate counts the new asset.
- Size of both installers in the PR body.

**Done means.** The Windows job of `desktop.yml` builds both and `e2e_smoke.py` passes on the offline one; `tools/gate_release.py` knows the asset; docs updated. `python3 tools/pre_pr.py` green. App-only window behaviour: no `.wasm` or CLI leg (state it in the PR body).

**Out of scope.** A fixed WebView2 version (+180 MB, never updated); an MSI; Windows 7 and 8.

**Follow-ups.** Closing step of the brief.
