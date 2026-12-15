//! `mzlab-cli lib default`: which spectral-library packages to download for these files (`lib-default/1`). The MS2 scans of each file are counted by polarity
//! and `mzlab_lib::pick` chooses against the catalogue, the same function the site and the app call for the button «Download recommended libraries».

use std::path::{Path, PathBuf};

use mzlab_core::error::{Error, Result};
use mzlab_lib::pick::{pick_json, Counts};

use crate::extract::{self, Parsed};
use crate::Outcome;

pub const HELP: &str = "mzlab-cli lib default: the library packages to download by default for these files, as JSON (lib-default/1: `polarity` pos, neg, both or none,
`reason`, `ms2_scans` by polarity, `gc_ei`, `packages` with `size_bytes`, `total_bytes`), the same choice as the button «Download recommended libraries» of the site and the app.

usage: mzlab-cli lib default FILE... --catalog PATH|URL [--out PATH]

  FILE...         the open files: their MS2 scans (level 2 and up, with a precursor) decide the polarity; only positive: ESI+, only negative: ESI-,
                  both: both; no file, or none with a known polarity: both. A ChemStation GC/MS file (DATA.MS) only: no LC package (`gc_ei`)
  --catalog PATH  `static/librerie/catalogo.json` of the site (a file, or an https address that is read with one GET and nothing else sent)
  --dry-run       accepted: this command only says what would be downloaded, it downloads and writes nothing (the download is the button's)
  --out PATH      write there instead of the standard output
exit codes: 0 answered, 2 usage, 4 a file or the catalogue is missing, not readable or not a libraries/2 catalogue, 6 --out not writable";

const VALUES: &[&str] = &["--catalog", "--out"];
const FLAGS: &[&str] = &["--dry-run"];

/// A ChemStation GC/MS file or a `.D` folder with one: electron ionisation without a precursor, for which no LC package helps.
fn is_gc(f: &Path) -> bool {
    let named = |p: &Path| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("data.ms"))
    };
    named(f)
        || (f.is_dir() && std::fs::read_dir(f).is_ok_and(|d| d.flatten().any(|e| named(&e.path()))))
}

/// The MS2 scans of one file by polarity: (positive, negative, unknown).
fn ms2_scans(f: &Path) -> Result<(u64, u64, u64)> {
    extract::with_tmp("libdefault", |tmp| {
        let s = extract::open_sample(f, None, tmp)?;
        let mut n = (0, 0, 0);
        for sc in s
            .routes
            .idx
            .scans
            .iter()
            .filter(|x| x.level >= 2 && x.precursor.is_some())
        {
            match sc.polarity.signum() {
                1 => n.0 += 1,
                -1 => n.1 += 1,
                _ => n.2 += 1,
            }
        }
        Ok(n)
    })
}

fn catalogue(what: &str) -> Result<String> {
    if what.starts_with("https://") {
        let r = ureq::get(what)
            .call()
            .map_err(|e| Error::new("err.file.index").with("detail", format!("{what}: {e}")))?;
        return r
            .into_string()
            .map_err(|e| Error::new("err.file.index").with("detail", format!("{what}: {e}")));
    }
    std::fs::read_to_string(what)
        .map_err(|e| Error::new("err.file.index").with("detail", format!("{what}: {e}")))
}

fn counts_of(files: &[PathBuf]) -> Result<Counts> {
    let mut c = Counts {
        files: files.len() as u64,
        ..Counts::default()
    };
    let mut gc = 0;
    for f in files {
        if is_gc(f) {
            gc += 1;
            continue;
        }
        let (p, n, u) = ms2_scans(f)?;
        c.pos += p;
        c.neg += n;
        c.unknown += u;
    }
    c.gc_ei = gc > 0;
    Ok(c)
}

fn run_with(p: &Parsed) -> Result<String> {
    let files: Vec<PathBuf> = p.pos.iter().map(PathBuf::from).collect();
    let cat = catalogue(p.get("--catalog").unwrap_or_default())?;
    let c = counts_of(&files)?;
    let counts = format!(
        "{{\"files\":{},\"pos\":{},\"neg\":{},\"unknown\":{},\"gc_ei\":{}}}",
        c.files, c.pos, c.neg, c.unknown, c.gc_ei
    );
    pick_json(&cat, &counts)
        .map_err(|e| Error::new("err.file.index").with("detail", format!("catalogue: {e}")))
}

pub fn run(args: Vec<String>) -> Outcome {
    let p = match extract::parse(args, VALUES, FLAGS) {
        Ok(Some(p)) => p,
        Ok(None) => return Outcome::ok(format!("{HELP}\n").into_bytes()),
        Err(e) => return Outcome::fail(&e),
    };
    if p.get("--catalog").is_none() {
        return Outcome::fail(
            "lib default needs --catalog PATH|URL (the catalogo.json of the site)",
        );
    }
    if let Some(f) = p.pos.iter().find(|f| !Path::new(f).exists()) {
        return Outcome::fail_error(&Error::new("err.cli.file").with("path", f.as_str()));
    }
    match run_with(&p) {
        Err(e) => crate::sample_select::fail(&e),
        Ok(doc) => crate::emit(doc + "\n", &p.out()),
    }
}

#[cfg(test)]
#[path = "lib_default_cmd_tests.rs"]
mod tests;
