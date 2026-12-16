# Panel layout file (`layout/1`) and `layout check`

A layout file says which panels a view holds and how they are arranged, as plain JSON that a person or an agent can write. Schema: `docs/schemi/layout-1.json`. Code: `crates/mzlab-core/src/viewlayout.rs` (checker, tests in `viewlayout_tests.rs`) and `crates/mzlab-cli/src/cmd/layout.rs` plus `layout_cmd.rs` (`mzlab-cli layout check FILE [--out PATH]`, answer `layout_check/1`, schema `docs/schemi/layout-check-1.json`).

## Rules
- The check only reads the file: it never opens data and never rewrites the layout. Unknown keys are listed in `unknown[]`, each problem in `problems[]` with an i18n key (`layout.notText`, `notPair`, `notCount`, `notObject`, `notBool`, `notList`, `badType`, `missing`) and a place.
- Exit 0 when the layout is valid, 1 when it has problems, 3 when the file is not a layout (`err.layout.notLayout`), 4 for a missing file.
- Not built yet: applying a layout to a loaded file and the `.wasm` export (issues #5452 UI and #5453 render).
