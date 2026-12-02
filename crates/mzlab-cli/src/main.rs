//! `mzlab-cli`: the logic is in `lib.rs` (the tests call it without starting a process).
//! A panic (the release profile aborts) still ends as an answer with exit 7 and, under `--json`, one `error/1`, never a bare signal 134.

use std::process::ExitCode;

fn answer(o: &mzlab_cli::Outcome) -> u8 {
    eprint!("{}", o.stderr);
    mzlab_cli::error_text::write_stdout(o, &mut std::io::stdout().lock())
}

fn main() -> ExitCode {
    // read as raw OS strings, after the hook is set below: a non-UTF-8 argument is an answer (exit 2), never a panic of `env::args`
    let raw: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let args: Vec<String> = raw
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let for_panic = args.clone();
    std::panic::set_hook(Box::new(move |info| {
        let said = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        let at = info
            .location()
            .map(|l| format!(" at {}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let code = answer(&mzlab_cli::error_text::panic_outcome(
            &for_panic,
            &format!("{said}{at}"),
        ));
        std::process::exit(i32::from(code));
    }));
    // debug builds only: lets the process test of the hook panic on purpose
    if cfg!(debug_assertions) && std::env::var_os("MZLAB_TEST_PANIC").is_some() {
        panic!("panic on purpose");
    }
    if let Some(i) = raw.iter().position(|a| a.to_str().is_none()) {
        return ExitCode::from(answer(&mzlab_cli::error_text::not_utf8_outcome(&args, i)));
    }
    let mut o = mzlab_cli::execute(&args);
    // the hint of a loop of calls: stderr only, never stdout or the exit code
    if let Some(h) = mzlab_cli::repeat_hint::hint(&args) {
        o.stderr.push_str(&h);
    }
    ExitCode::from(answer(&o))
}
