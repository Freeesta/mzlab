//! `mzlab-cli method check METHOD FILE [--sample ID] [--out PATH]`: a method file against a data file, the rows the Method window of the site and the app shows
//! (`methodcheck::check_against`, the same bytes). A difference is a result, never a refusal: the rows are always written; exit 1 says there is one.

use std::path::{Path, PathBuf};

use mzlab_core::error::{Error, Result};
use mzlab_core::json::{self, Out};
use mzlab_core::labmethods::Lab;
use mzlab_core::methodcheck::{check_against, write_rows};

use crate::Outcome;

pub const HELP: &str = "mzlab-cli method check: a method file against a data file, as {\"schema\":\"method_check/1\",...}: the rows the Method window shows.

usage: mzlab-cli method check METHOD FILE [--sample ID] [--json] [--out PATH]

  METHOD      a method file the program reads (.dam, or a Thermo .meth)
  FILE        an mzML, or any single file the app reads (.raw, mzXML, .wiff, ...)
  --sample ID the sample of a file with several (.wiff), by its id from `sample list`; default the first; an id the file does not have: exit 5
  --json      accepted for scripts: the output is always JSON
  --out PATH  write there instead of the standard output

checks[]: one per item of the file ({item, kind, differences, rows[]}); a row is {what, method, data, status} with status ok, diff or na (not comparable);
what, method and data are plain text or a message {key, params}. status: match (no row differs), differs (at least one does).
A difference is not an error: the rows are written (with --json and exit 1 they are the `report` of an error/1) and the exit code is 1. A method that cannot be read stops with exit 4.
exit codes: 0 match, 1 differs, 2 usage, 4 method or file unreadable, 5 a sample id the file does not have, 6 output not written";

type Parsed = (PathBuf, PathBuf, Option<u32>, Option<PathBuf>);

fn parse(args: Vec<String>) -> std::result::Result<Option<Parsed>, String> {
    let (mut files, mut sample, mut out) = (Vec::new(), None, None);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--help" | "-h" => return Ok(None),
            "--json" => {}
            "--sample" => sample = Some(crate::items_cmd::sample_id(it.next())?),
            "--out" => out = Some(PathBuf::from(it.next().ok_or("--out needs a path")?)),
            o if o.starts_with("--") => return Err(format!("unknown option {o}")),
            _ => files.push(PathBuf::from(a)),
        }
    }
    match <[PathBuf; 2]>::try_from(files) {
        Ok([m, f]) => Ok(Some((m, f, sample, out))),
        Err(_) => Err("method check needs a method file and a data file".into()),
    }
}

fn base(p: &Path) -> String {
    p.file_name()
        .map_or(String::new(), |n| n.to_string_lossy().into_owned())
}

/// The document and the number of rows that differ.
fn check(method: &Path, file: &Path, sample: Option<u32>, tmp: &Path) -> Result<(String, usize)> {
    let bytes = std::fs::read(method)
        .map_err(|_| Error::new("err.cli.file").with("path", method.display()))?;
    let lab = Lab::read(&base(method), bytes);
    let m = lab
        .res
        .as_ref()
        .map_err(|why| Error::new("err.dam.unreadable").with("message", why.clone()))?;
    let mut s = crate::extract::open_sample(file, sample, tmp)?;
    let items = mzlab_core::lr::open_items(
        &mut s.routes.idx,
        &mut s.mzml,
        &s.name,
        &mzlab_core::lr::Sample::default(),
    )?;
    let mut o = Out::default();
    o.raw("{\"schema\":\"method_check/1\",\"method\":")
        .str(&lab.name)
        .raw(",\"file\":")
        .str(&s.name)
        .raw(",\"checks\":[");
    let mut total = 0;
    for (i, it) in items.iter().enumerate() {
        let name = json::parse(it.info.as_bytes())?
            .get("file")
            .and_then(json::Value::str)
            .unwrap_or(&s.name)
            .to_string();
        let data = mzlab_core::itemroutes::item_method(&s.routes.idx, &mut s.mzml, &name)?;
        let v = json::parse(data.as_bytes())?;
        let rows = check_against(&v, m);
        let n = rows.iter().filter(|r| r.status == "diff").count();
        total += n;
        o.raw(if i > 0 { "," } else { "" })
            .raw("{\"item\":")
            .str(&name)
            .raw(",\"kind\":")
            .str(v.get("kind").and_then(json::Value::str).unwrap_or(""))
            .raw(",\"differences\":")
            .int(n as i64)
            .raw(",\"rows\":");
        write_rows(&rows, &mut o);
        o.raw("}");
    }
    o.raw("],\"differences\":")
        .int(total as i64)
        .raw(",\"status\":")
        .str(if total == 0 { "match" } else { "differs" })
        .raw("}");
    Ok((o.0, total))
}

pub fn run(args: Vec<String>) -> Outcome {
    let (method, file, sample, out) = match parse(args) {
        Ok(Some(p)) => p,
        Ok(None) => return Outcome::ok(format!("{HELP}\n").into_bytes()),
        Err(e) => return Outcome::fail(&e),
    };
    match crate::extract::with_tmp("mcheck", |tmp| check(&method, &file, sample, tmp)) {
        Err(e) => crate::sample_select::fail(&e),
        Ok((t, differs)) => {
            let mut o = crate::emit(t + "\n", &out);
            if o.code == 0 && differs > 0 {
                o.code = crate::exit::DATA;
                o.stderr = format!("{differs} rows differ between the method and the data file: see rows[].status\n");
            }
            o
        }
    }
}

#[cfg(test)]
#[path = "method_check_tests.rs"]
mod tests;
