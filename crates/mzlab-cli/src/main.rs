//! `mzlab-cli`: the logic is in `lib.rs` (the tests call it without starting a process) and `entry.rs` (the process body,
//! shared with the desktop app's `mzlab cli`).

use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::from(mzlab_cli::entry::run_os(
        std::env::args_os().skip(1).collect(),
    ))
}
