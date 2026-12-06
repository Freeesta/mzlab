Read docs/coda/BRIEF.md.

# OLD-PC-REQUIREMENTS: declare and test the minimum computer

**Goal.** Write down the minimum computer for the desktop app and the CLI (Windows, macOS, Linux versions; RAM; cores; disk) next to the browser minimum already declared (Chrome/Edge 111, Firefox 121, Safari 16.4), and prove it with a measurement on a constrained machine: 2 cores, 4 GB RAM (and a 2 GB run), slow CPU. Lab instrument PCs are often old; the owner wants mzLab to run on them instead of buying new ones.

**Why.** Owner decision of 6 Dec 2026 (permacomputing principle "care for all hardware"). Today no minimum is written for the app or the CLI.

**Read first.** `docs/agenti/rust-desktop.md` (Tauri v2, WebView2 on Windows), `docs/agenti/wasm-potential.md` §8 (browser minimum), `docs/agenti/measurements-machines.md`, `docs/agenti/memory.md`, `docs/agenti/memory-limits.md`.

**Work.** 1. Find the real floors from the toolchain and dependencies (Rust target minimum OS, Tauri v2 and WebView2/WebKitGTK, `macOS` deployment target in `tauri.conf.json`), cite each source. 2. A measurement tool (not a gate, like `misura_macchine.py`) that runs a typical CLI chain on synthetic data under `taskset`/cgroup or `systemd-run` limits (cores, memory) and records time and peak memory. 3. One CI test that runs a small CLI chain with a memory limit and fails only if it crashes or runs out of memory (never on a time number). 4. One new area doc `requirements.md` next to the others (INDICE row) and a short user-facing "Minimum computer" section through `lang/` keys where the site already lists browsers.

**Done means.** Floors documented with sources; the measurement table in the doc; the CI test green; any place where mzLab needs more than the declared floor is a follow-up row, not a silent raise.

**Out of scope.** Changing the browser minimum; new CLI commands (catalog is full); real data.

**Follow-ups.** Closing step of the brief.
