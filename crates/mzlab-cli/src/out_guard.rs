//! The one guard of `--out` for every command (the CLI's own flag: the site and the app have none): an output that is an input, or a member of an
//! input dataset, is a usage refusal before the command runs, and `--out -` is refused (it would be a file named `-`, not stdout).

use std::path::{Path, PathBuf};

use mzlab_core::error::Error;

use crate::Outcome;

/// Commands that decide this themselves: `sample import` has its own key for it; `file convert --out` is a folder that may be its input's folder.
const OWN: &[&str] = &["sample import", "file convert"];

/// `p` with symlinks and `..` resolved; a path that is not there yet is its folder plus its name.
pub(crate) fn resolve(p: &Path) -> Option<PathBuf> {
    p.canonicalize().ok().or_else(|| {
        let dir = p
            .parent()
            .filter(|d| !d.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Some(dir.canonicalize().ok()?.join(p.file_name()?))
    })
}

/// The `--out` values (`--out V` and `--out=V`) and every other word of the line, which may be an input.
fn split(args: &[String]) -> (Vec<&str>, Vec<&str>) {
    let (mut outs, mut rest) = (Vec::new(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--out" {
            outs.extend(it.next().map(String::as_str));
        } else if let Some(x) = a.strip_prefix("--out=") {
            outs.push(x);
        } else if !a.starts_with('-') {
            rest.push(a.as_str());
        }
    }
    (outs, rest)
}

/// A folder that holds one acquisition: its members are not places for an answer.
fn is_dataset_dir(p: &Path) -> bool {
    let n = p.to_string_lossy().to_lowercase();
    p.is_dir() && (n.ends_with(".d") || n.ends_with(".raw"))
}

/// The input `out` collides with: the input itself, its `.wiff`/`.wiff.scan` companion, or a path inside a `.D`/`.d`/`.raw` folder.
fn collides(out: &Path, input: &Path) -> bool {
    let Some(real) = resolve(input) else {
        return false;
    };
    if is_dataset_dir(&real) {
        return out.starts_with(&real);
    }
    // a folder given as `--out` holds the answer; only a file is overwritten
    let overwrites = !out.is_dir();
    let pair = mzlab_lettori::pair::companion_in_dir(&real).and_then(|c| c.found);
    overwrites && (out == real || pair.and_then(|p| resolve(&p)).is_some_and(|p| p == out))
}

/// The command, unless the line asks for an `--out` that the guard refuses (then that refusal, and nothing ran).
pub(crate) fn run(command: &str, run: fn(Vec<String>) -> Outcome, args: Vec<String>) -> Outcome {
    check(command, &args).unwrap_or_else(|| run(args))
}

/// `Some(refusal)` when the command line asks for an `--out` that is `-` or that would overwrite one of its inputs; nothing was written.
pub(crate) fn check(command: &str, args: &[String]) -> Option<Outcome> {
    if OWN.contains(&command) {
        return None;
    }
    let (wanted, inputs) = split(args);
    if wanted.is_empty() {
        return None;
    }
    if wanted.contains(&"-") {
        return Some(Outcome::fail_error(&Error::new("err.cli.out.dash")));
    }
    for o in wanted {
        let Some(out) = resolve(Path::new(o)) else {
            continue;
        };
        if let Some(i) = inputs
            .iter()
            .find(|i| Path::new(i).exists() && collides(&out, Path::new(i)))
        {
            let e = Error::new("err.cli.out.input")
                .with("path", o)
                .with("input", i);
            return Some(Outcome::fail_error(&e));
        }
    }
    None
}

#[cfg(test)]
#[path = "out_guard_tests.rs"]
mod tests;
