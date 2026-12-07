# Minimum computer (site, desktop app, CLI)

The oldest computer mzLab is declared to run on, where each floor comes from, and the measurement that backs it. Lab instrument PCs are often old: the owner wants mzLab to run on them (permacomputing: "care for all hardware"). The user sees the short form in the (i) box of the header (`help.header.minimum`; the app line `help.header.minimum.app` only where the site offers the app download, `help.js`).

## Declared floor
| | Site (browser) | Desktop app | CLI (`mzlab-cli`) |
|---|---|---|---|
| Windows | Chrome/Edge 111, Firefox 121 | 64-bit Windows 10 or 11 | prebuilt: 64-bit Windows 10 or 11 (static C runtime) |
| macOS | Safari 16.4 (macOS 11 Big Sur or later), Chrome 111, Firefox 121 | macOS 11 Big Sur or later, Intel or Apple silicon (`bundle.macOS.minimumSystemVersion`) | prebuilt: macOS 11 on Apple silicon, macOS 10.12 on Intel |
| Linux | Chrome 111, Firefox 121 | glibc 2.35 and WebKitGTK 4.1: Ubuntu 22.04, Debian 12 or later | prebuilt: any 64-bit Linux, x86_64 or ARM64 (static musl) |
| CPU | any 64-bit | any 64-bit x86 (no `target-cpu`: baseline SSE2) or Apple silicon | as the app |
| Cores, memory | 2 cores, 4 GB | 2 cores, 4 GB | 2 cores, 4 GB (measured: 2 GB is enough, below) |
| Disk | the browser's storage (OPFS) | 1 GB for the app, plus about 1.5 times the files opened | about 1.5 times the files opened |

The browser floor is fixed in `wasm-potential.md` §8 (the only place that changes it); it is repeated here only to sit beside the others. 32-bit Windows, Windows 7 and 8.1 are below the floor (see Gaps).

## Where each floor comes from
- **Rust 1.97** (`rust-toolchain.toml`) targets: `x86_64-pc-windows-msvc` Windows 10+, `x86_64-unknown-linux-gnu` kernel 3.2+ and glibc 2.17+, `aarch64-apple-darwin` macOS 11.0+, `x86_64-apple-darwin` macOS 10.12+, `*-linux-musl` musl 1.2.5 statically linked ([platform support](https://doc.rust-lang.org/rustc/platform-support.html), [apple-darwin](https://doc.rust-lang.org/rustc/platform-support/apple-darwin.html), [musl 1.2.5](https://blog.rust-lang.org/2025/12/05/Updating-musl-1.2.5)). No `target-cpu` or native `target-feature` in `.cargo/config.toml` (only the wasm target has `+simd128`).
- **Tauri 2.12** (`Cargo.lock`): Windows 7+ and macOS 10.15+ for the framework ([prerequisites](https://v2.tauri.app/guides/prerequisites/)); bundle default `LSMinimumSystemVersion` 10.13 ([macOS bundle](https://v2.tauri.app/distribute/macos-application-bundle/)); `tauri.conf.json` sets `bundle.macOS.minimumSystemVersion` `11.0` (test `macos_bundle_declares_macos_11`). WebView2 is preinstalled from Windows 10 1803 (same page).
- **WebView2 on Windows 7/8.1**: the last runtime is 109 ([Microsoft](https://blogs.windows.com/msedgedev/2022/12/09/microsoft-edge-and-webview2-ending-support-for-windows-7-and-windows-8-8-1)), Chromium 109 < the page's floor 111, and Rust's Windows target is 10+: the app floor is Windows 10.
- **macOS**: the page in the app runs in the system WebKit, and part of it is `.wasm` with SIMD (`mzlab-lib-wasm`, `desktop.yml`): it needs Safari 16.4's WebKit, which Apple ships for macOS Big Sur and later ([Safari 16.4](https://support.apple.com/en-gw/102843)). So the app floor is macOS 11, which the bundle declares (`minimumSystemVersion`), and macOS 10.13-10.15 refuses the app with the system's own message.
- **Linux app**: built on `ubuntu-22.04` (`desktop.yml`) against `libwebkit2gtk-4.1`: the AppImage and `.deb` need the build's glibc 2.35 or newer and WebKitGTK 4.1.
- **Prebuilt CLI** (`release.yml`, `cli-main.yml`): `mzlab-cli-linux-x86_64` and `-linux-aarch64` (static musl: no glibc floor), `mzlab-cli-macos-aarch64` (`macos-latest`) and `mzlab-cli-macos-x86_64` (`macos-15-intel`), with `MACOSX_DEPLOYMENT_TARGET` pinned to Rust's default 11.0 and 10.12 and checked in the Mach-O header; `mzlab-cli-windows-x86_64.exe` (`windows-latest`, `+crt-static`: no Visual C++ Redistributable needed, checked). Release and manual runs only; `cli-main.yml` stays Linux x86_64.
- **Memory budget**: the native engine takes a quarter of the RAM, never under 1024 MB (`budget_auto.rs`, `NATIVE_BUDGET_MB`); RAM comes from `/proc/meminfo` or `sysctl hw.memsize`, so on Windows it is unknown and the budget is the 1024 MB floor (`ramUnknown`). On a 4 GB computer the budget is 1024 MB; the chain below peaks far under it.

## Measurement (old computer imitated on Linux)
Tool: `python3 tools/measure_old_pc.py --md OUT.md [--json OUT.json] [--size small|lab] [--configs C:MB:X,...]` (report, not a gate; never fails on a number). It writes synthetic data (`dati_sintetici.full_scan`, `synthetic_data_large.py`; no lab data) and runs a typical chain: `file index` of every file (`--cache`), `trace xic` of three ions per LR file, one `peak table --traces ... --auto`, `sample table` and a Flow run (index, detect@2, align, gap fill, CSV).

Limits per configuration: cores by CPU affinity (`taskset`), memory by `RLIMIT_DATA` (`prlimit --data`: private writable memory, reserved malloc arenas do not count), a slow CPU by SIGSTOP/SIGCONT of the process group (`cpulimit`-style, 4× = 25 % of every 100 ms). Peak = `ru_maxrss` of the child; `≤` means not above the launcher's own peak (exec keeps the old image's high-water mark).

Machine: cloud container, 4 CPUs, 15 GB, release build; `--size lab` (7 LR Full Scan + 6 HR files of 3000 scans, 582 MB). Cells: wall s / peak MB.

| step | 4 cores, no ceiling, 1× | 2 cores, 4 GB, 1× | 2 cores, 2 GB, 1× | 2 cores, 4 GB, 4× slower | 1 core, 2 GB, 4× slower |
|---|---|---|---|---|---|
| file index (13 files, 582 MB) | 5.9 / 152 | 6.5 / 151 | 5.5 / 151 | 23.2 / 152 | 27.4 / 147 |
| trace xic (each of 7 LR files) | 0.01 / ≤ 13 | 0.01 / ≤ 13 | 0.02 / ≤ 13 | 0.01 / ≤ 13 | 0.02 / ≤ 13 |
| peak table --auto (LR) | 0.02 / ≤ 11 | 0.02 / ≤ 11 | 0.02 / ≤ 11 | 0.01 / ≤ 11 | 0.02 / ≤ 11 |
| sample table (HR) | 0.44 / ≤ 11 | 0.51 / ≤ 12 | 0.45 / ≤ 12 | 1.81 / ≤ 12 | 1.73 / ≤ 12 |
| flow run (HR) | 5.8 / 275 | 12.1 / 125 | 11.3 / 123 | 49.2 / 122 | 55.7 / 109 |
| **whole chain** | 12.2 / 275 | 19.2 / 151 | 17.4 / 151 | 74.4 / 152 | 84.9 / 147 |

- Every configuration finished with every step at exit 0; the 2 GB ceiling changes nothing (peak 151 MB). The Flow run's peak follows the cores (275 MB on 4, 109-125 on 1-2): its workers run at once.
- Disk: 824 MB written for 582 MB of data (index cache plus the run's outputs): about 1.4 times the data, hence "1.5 times" above.
- A 3 MB ceiling makes `file index` refuse cleanly (`error.memoryBudget`, exit 2), not crash.
- Limits: one round, one machine; RAM size is not imitated (the budget still reads 15 GB here, so it is less strict than a real 4 GB machine, where it would be 1024 MB: still 4× the peak). The desktop app (webview) is not measured here: its page side is in `measurements-machines.md` (JS heap ~65 MB, engine 32 MB) and `memory-limits.md`.

## CI test
`tests/test_old_pc_limits.py`: the same chain (`--size small`, 3 + 3 files) with 2 cores and a 2048 MB ceiling; fails only if a step exits non-zero or dies (crash, out of memory), never on a time. About 2 s with the prebuilt `mzlab-cli`; Linux only (affinity, rlimit); it calls cargo, so `ci_pytest_aree.py` runs it only when the diff reaches the CLI (and always on push).

## Gaps (follow-up rows, not raised silently)
- `WIN7-LAB-PCS`: Windows 7/8.1 instrument PCs cannot run the app (Rust, WebView2) nor the site (Chrome 109, Firefox ESR 115): only a tier-3 `x86_64-win7-windows-msvc` CLI could; owner decision.
- `APP-OLD-PC-MEASURE`: the desktop app itself under the same limits (xvfb, Linux AppImage).
