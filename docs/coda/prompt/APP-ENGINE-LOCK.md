Read docs/coda/BRIEF.md.

# APP-ENGINE-LOCK: Long file work leaves the app's engine lock and main thread

**Goal.** No desktop route converts, validates or copies a whole file while it holds the engine mutex, and no sync command does file I/O on the main thread.

**Why.** While one of them runs, every chart request of every open file waits, with no progress and no Cancel: the app looks frozen for the length of a conversion.

**Read first.** `crates/mzlab-desktop/src/rpc.rs:380-420` (what is already routed before the lock: `nat2mzml`, `mzml2cen`, `lr_cancel`), `rpc_msn.rs`, `rpc_lr.rs`, `main.rs`.

**Evidence.** Found by AUDIT-B on `origin/main` fef1f149; re-check every line before coding. Read in the code, not run (the window build is not available in the cloud).
- `rpc.rs:418` takes `eng` for every op not routed earlier. Under it:
  - `rpc.rs:231` `"msngrafo"` -> `rpc_msn.rs:33-38` -> `derived_mzml` (`:76-118`): a native sample is converted whole to a temp mzML (`:109`, progress `|_, _| {}`) and indexed (`:112`, `build(.., None)`: no stop).
  - `rpc_lr.rs:188` `lr_valida` -> `validate_mzml` (`:232-238`): validates a whole mzML and uses nothing of `eng`.
  - `rpc_lr.rs:97` `lr_put`: `std::fs::copy` of a temp mzML.
- Main thread: `main.rs:160-165` `data_list` is a sync command that walks a folder (`mzlab_cli::folder_cmd::list`, `folder_cmd.rs:180`: depth 3, 3000 items, a stat per member); `main.rs:96` `save_copy` and `:114` `conv_save` copy GB files on the async runtime without `spawn_blocking`; `startup.rs:37` `update::recover` -> `validate_web` (`update.rs:602`) hashes all of `<data>/web` before the window opens.

**Done means.** 1. The three ops run before the lock (taking it only to read what they need), `msngrafo` with progress and stop. 2. A test that fails today (it blocks), a new integration test of `mzlab-desktop` named `engine_lock`: `msngrafo` on a native synthetic sample (or `lr_valida` on a large synthetic mzML) in one thread; `lr_stat` of another open file answers within a bound meanwhile. 3. The sync commands become `async` with `spawn_blocking`; a source test that no sync `#[tauri::command]` reaches `folder::list`, `save_copy`, `conv_save`. 4. Time held under the lock before and after, on a stated synthetic size, in the PR body. 5. Answers keep their bytes (`parity_msn.rs`, `rpc.rs` tests). Guards not raised: compact `commands --json` < 33,000 B (32,988 B today, 12 B of room), docs <= 25,600 B, `.wasm` caps per `docs/agenti/wasm-caps.md` (`rotte` does not grow); module bytes before and after in the PR body.

**Out of scope.** The security items of `study-security.md`; the conversion queue outcome (APP-CONV-PARTIAL).

**Follow-ups.** Closing step of the brief: delete your row and this file; name each concrete follow-up in the PR body and add its row and prompt.
