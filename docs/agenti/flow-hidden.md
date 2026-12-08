# Flow hidden from the interface

Flow (the tab, `flow/`, the Tabui package) is dormant: the code stays, the interface does not show it, in the site and in the app (same page).
- **Switch**: `?flow=1` in the address, or `localStorage mzlab.dev.flow = 1`; `?flow=0` wins over the stored value. Read once by `tpmine-loader.js` in `flowOn()`; result in `window.MZLAB_FLOW` and `FEATURES.flow` (`features.js`).
- **Off** (default): the `#nav` tab is removed before the first paint, the package `static/mzfinder/` is never downloaded, `#/flow` stays on Data, the assistant group of the settings (`settings.js`, research profile) is not drawn, no text points to it (`phone.feature.traces`, `normative.lib.intro`, `msngrafo.file.open.tip` rewritten).
- **Untouched**: `mzlab-cli flow *`, the Rust engine, the schemas, the catalogs and every Flow node test (`tests/flow_*.js`, parity): the CLI is made for agents and its parity tests do not use the page.
- **Show it again for everybody**: make `flowOn()` return true (one line), then remove `flow_hidden` from the tests that want the default.
- **Tests**: `tests_e2e/lib.py` sets `mzlab.dev.flow = 1` in every context, so the Flow e2e run as before; `flow_hidden=True` keeps the real default; `e2e_flow_nascosto` proves the hidden page (no tab, no package request, `#/flow`, `?flow=1`, `?flow=0` over the stored switch).
