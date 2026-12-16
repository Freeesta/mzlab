#!/usr/bin/env bash
# `cargo` for the .wasm of the SITE: tools/cargo_wasm.sh build --locked --release --target wasm32-unknown-unknown -p <crate> ...
# Adds `-Zlocation-detail=none` (no file:line in the panic payload of the .wasm, ~40-80 KB per module; the message stays for the crash hook) on the pinned stable rustc through RUSTC_BOOTSTRAP.
# The variable lives only here: .cargo/config.toml and every native build (CLI, desktop, tests) never see it (tests/test_guardie_regole.py).
set -eu
# MZLAB_WASM_CDYLIB=1 (every site module): `build` becomes `rustc --crate-type cdylib`, the cdylib alone. With the rlib beside it (the tests link it) cargo
# drops `lto = true`; a module is 6-11 % smaller with it, at the same speed and with the same bytes out (docs/agenti/wasm-potential.md §10).
if [ "${MZLAB_WASM_CDYLIB:-}" = 1 ] && [ "${1:-}" = build ]; then shift; set -- rustc "$@" --crate-type cdylib; fi
# Two codegen units for the ENGINE .wasm only (`-p mzlab-wasm`; the shared `release` profile keeps one unit for the native builds): the engine is 2.9 % smaller (gzip 1.2 %)
# with the same index/table bytes and speed within noise (docs/agenti/wasm-potential.md §11, WASM-CGU-2-ADOPT). The libraries module grew 1.3 % with two units
# (677,599 -> 686,538 B, CI), so the other modules stay at one unit until each is measured. The caps follow the CI size lines.
case " $* " in *" -p mzlab-wasm "*) export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=2 ;; esac
RUSTC_BOOTSTRAP=1 exec cargo --config 'target.wasm32-unknown-unknown.rustflags=["-Zlocation-detail=none"]' "$@"
