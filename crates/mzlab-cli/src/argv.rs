//! One check for the commands that take positional words only: an argument that looks like an option is an error, never a file name.

use mzlab_core::Error;
use std::io::Read;

/// `args` unchanged when none is an unknown option (a bare `-` is stdin and stays); otherwise `err.cli.usage` naming the first.
pub(crate) fn no_options(args: &[String]) -> Result<(), Error> {
    match args.iter().find(|a| a.len() > 1 && a.starts_with('-')) {
        Some(a) => Err(Error::new("err.cli.usage").with("message", format!("unknown option {a}"))),
        None => Ok(()),
    }
}

/// The bytes of the file `path`, or of the standard input when `path` is `-` (so it works on Windows too, unlike `/dev/stdin`).
pub(crate) fn read_input(path: &str) -> std::io::Result<Vec<u8>> {
    if path != "-" {
        return std::fs::read(path);
    }
    let mut v = Vec::new();
    std::io::stdin().lock().read_to_end(&mut v)?;
    Ok(v)
}

/// The non-empty lines of the file `src` (or of stdin for `-`), a trailing `\r` cut: one name each.
pub(crate) fn names(src: &str) -> Result<Vec<String>, String> {
    let b = read_input(src).map_err(|e| format!("{src}: {e}"))?;
    let text = String::from_utf8(b).map_err(|e| format!("{src}: {e}"))?;
    Ok(text
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::no_options;

    #[test]
    fn options_are_rejected_and_stdin_is_not() {
        let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(no_options(&v(&["a.json", "-"])).is_ok());
        assert!(no_options(&v(&["a.json", "--bogus"])).is_err());
        assert!(no_options(&v(&["-x"])).is_err());
    }
}
