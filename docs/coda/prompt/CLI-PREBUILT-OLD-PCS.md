Read docs/coda/BRIEF.md.

# CLI-PREBUILT-OLD-PCS: prebuilt CLI for 64-bit Windows and Intel macOS

**Goal.** Add `mzlab-cli-windows-x86_64.exe` (`x86_64-pc-windows-msvc`, Windows 10+) and `mzlab-cli-macos-x86_64` (`x86_64-apple-darwin`, macOS 10.12+) to `release.yml` beside the Linux and Apple-silicon binaries, with `SHA256SUMS` and the smoke test of `tools/cli_smoke.py`.

**Why.** `docs/agenti/requirements.md` (Gaps): old lab PCs are mostly 64-bit Windows and Intel Macs, and today they can only build the CLI from source. Keep CI cost low: release and manual runs only, never on every push.

**Read first.** `docs/agenti/release.md`, `docs/agenti/cli-agenti.md` (Prebuilt binaries), `docs/agenti/requirements.md`, `.github/workflows/release.yml`, `tools/cli_smoke.py`.

**Done means.** Both binaries in a draft release built by `workflow_dispatch`, smoke-tested on their own runner; the docs list them; `requirements.md` CLI column updated and its Gaps line removed.

**Out of scope.** Signing (owner); Windows on ARM; 32-bit.

**Follow-ups.** Closing step of the brief.
