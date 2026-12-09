Read docs/coda/BRIEF.md.

# MAP-CASCADE: chromatogram cascade view of the map

**Goal.** A view where each m/z with real signal (above the background) is one chromatogram line, stacked by m/z with its value written beside it (ridgeline). Easier to read and print than a surface for low-resolution data.

**Do.** Engine (Rust) picks the channels (top N by background-free height, N default 15, shown and editable) and returns the traces; site (.wasm) and app/CLI (`--json`, figure export) with a byte parity test; site draws it as a map panel option. Listed in the agent catalogs within the catalog guards.

**Read first.** `docs/agenti/data-map.md`, `docs/agenti/cli-agenti.md`, `docs/agenti/cli-catalog.md`, existing trace routes (`trace xic`).

**Done means.** Parity test, CLI route with stable keys, e2e on `FullScan-0min`.

**Out of scope.** Anything not named in the goal; defaults not named here.

**Follow-ups.** Closing step of the brief.
