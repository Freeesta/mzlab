//! `mzlab-cli file sequence FILE [--json] [--out PATH]`: the table of a Thermo Xcalibur sequence (`.sld`) as `sequence/1`, the document of
//! `mzlab_core::sequence` (the same bytes the site and the app give). The file is read as it is: nothing it names is opened.

use mzlab_core::error::{Error, Result};

use crate::Outcome;

pub const HELP: &str = "mzlab-cli file sequence: the rows of a Thermo Xcalibur sequence file (.sld): vial, injection volume, sample id, comment, methods, raw file and data folder, with the header, as JSON (sequence/1).

usage: mzlab-cli file sequence FILE [--json] [--out PATH]

  FILE        a .sld sequence file (versions 57 to 66; 63, 64 and 66 are verified on real files)
  --json      accepted for scripts: the output is always JSON
  --out PATH  write there instead of the standard output

rows[]: row, number, vial, injection_volume, sample_weight, sample_volume, istd_amount, dilution, sample_id, comment, user_labels, instrument_method, processing_method, raw_file, data_folder.
A value the file leaves empty is absent. `read` says how many rows the file declares and how many were read; `warnings[]` names a part that is not decoded
(`meta.notDecoded`) or a table cut inside its rows (`meta.truncated`): the rows read are kept. Nothing named in a row is opened; link a row to a .raw by its file name.
exit codes: 0 ok, 2 usage, 4 file unreadable (not a sequence, a version not read, cut before its first row), 6 --out not writable";

/// The `sequence/1` text of the file at `path`.
fn document(path: &std::path::Path) -> Result<String> {
    let bytes =
        std::fs::read(path).map_err(|_| Error::new("err.cli.file").with("path", path.display()))?;
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    mzlab_core::sequence::read(&bytes, &name).map(|s| mzlab_core::sequence::to_json(&s))
}

pub fn run(args: Vec<String>) -> Outcome {
    let (mut file, mut out) = (None, None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--help" | "-h" => return Outcome::ok(format!("{HELP}\n").into_bytes()),
            "--json" => {}
            "--out" => match it.next() {
                Some(p) => out = Some(std::path::PathBuf::from(p)),
                None => return Outcome::fail("--out needs a path"),
            },
            // a name that starts with a dash is an option, never the input: the overwrite guard of --out skips such arguments (pass ./-name)
            o if o.starts_with('-') => return Outcome::fail(&format!("unknown option {o}")),
            _ if file.is_none() => file = Some(std::path::PathBuf::from(a)),
            _ => return Outcome::fail("file sequence takes one file"),
        }
    }
    let Some(file) = file else {
        return Outcome::fail("file sequence needs a file");
    };
    match document(&file) {
        Ok(t) => crate::emit(t + "\n", &out),
        Err(e) => Outcome::fail_error(&e),
    }
}

#[cfg(test)]
#[path = "sequence_cmd_tests.rs"]
mod tests;
