//! `mzlab-cli trace cascade FILE`: the chromatogram cascade of the RT x m/z map, the JSON of `api/mapcascade` (`mzlab_core::maproute`, the same function
//! as the site and the app): the m/z columns with real signal, each as one trace over RT. `--set NAME=VALUE` are the query names of the route.

use std::collections::HashMap;
use std::path::PathBuf;

use mzlab_core::error::{Error, Result};
use mzlab_core::originroute::ItemMeta;
use mzlab_core::routes::Query;

use crate::Outcome;

pub const HELP: &str = "mzlab-cli trace cascade: the chromatogram cascade of the RT x m/z map of a file, as JSON.

usage: mzlab-cli trace cascade FILE [--sample ID] [--set NAME=VALUE...] [--out PATH | --figure PATH]

  FILE        an mzML, or any single file the app reads (.raw, mzXML, .wiff, ...)
  --sample ID the sample of a file with several (.wiff), by its id from `sample list`; default the first
  --set       n=15 (channels, 1-100), bg=1|0 (constant background taken away, default 1), level=N, rt0=MIN, rt1=MIN, mz0=MZ, mz1=MZ (a region; all four),
              nrt=N, nmz=N (cells of the region), mzscale=lin|log (log: cells of equal ppm, high resolution only), agg=max|mean
  --out PATH  write there instead of the standard output
  --figure PATH write the ridgeline as a figure instead of the JSON: SVG, or PNG when PATH ends in .png (needs a build with --features png); the SVG is
              the same bytes as `api/mapcascade&fig=svg` of the site and the app; the answer is {\"figure\",\"format\",\"bytes\"}
  output      {\"rt0\",\"rt1\",\"nrt\",\"mz0\",\"dmz\"|\"dlog\",\"nmz\",\"level\",\"region\",\"bg\",\"hr\",\"n\",\"sep\",
              \"channels\":[{mz,height,rt_apex,col,data}]} ordered by m/z; data = the trace over the nrt RT cells, float32 little-endian in base64
exit codes: 0 ok, 2 usage, 4 a file missing or unreadable, 5 a sample id the file does not have";

const NAMES: [&str; 12] = [
    "n", "bg", "level", "rt0", "rt1", "mz0", "mz1", "nrt", "nmz", "mzscale", "agg", "k",
];

struct Request {
    file: PathBuf,
    sample: Option<u32>,
    query: Query,
    out: Option<PathBuf>,
    figure: Option<PathBuf>,
}

fn parse(args: Vec<String>) -> std::result::Result<Option<Request>, String> {
    let mut it = args.into_iter();
    let (mut file, mut query, mut out, mut sample, mut figure) =
        (None, Vec::new(), None, None, None);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--sample" => sample = Some(crate::items_cmd::sample_id(it.next())?),
            "--out" => out = Some(PathBuf::from(it.next().ok_or("--out needs a path")?)),
            "--figure" => figure = Some(PathBuf::from(it.next().ok_or("--figure needs a path")?)),
            "--set" => {
                let kv = it.next().ok_or("--set needs NAME=VALUE")?;
                let (k, v) = kv.split_once('=').ok_or("--set needs NAME=VALUE")?;
                let k = k.rsplit('.').next().unwrap_or(k);
                if !NAMES.contains(&k) || k == "k" {
                    return Err(format!("unknown parameter {k}"));
                }
                query.retain(|(n, _): &(String, String)| n != k);
                query.push((k.to_string(), v.to_string()));
            }
            "--help" | "-h" => return Ok(None),
            o if o.starts_with("--") => return Err(format!("unknown option {o}")),
            o if file.is_none() => file = Some(PathBuf::from(o)),
            o => return Err(format!("one file only ({o})")),
        }
    }
    let file: PathBuf = file.ok_or("cascade needs a file (see --help)")?;
    if sample.is_some() && crate::extract::is_mzml(&file) {
        return Err(
            "--sample is for a file of several samples (.wiff, ...), an mzML holds one".into(),
        );
    }
    if figure.is_some() && out.is_some() {
        return Err("--figure and --out are two outputs: use one".into());
    }
    if figure.is_some() {
        query.push(("fig".into(), "svg".into()));
    }
    query.push(("k".into(), "0".into()));
    let query = Query(query);
    if !mzlab_core::maproute::valid_cascade_query(&query) {
        return Err("invalid cascade parameters (see --help)".into());
    }
    Ok(Some(Request {
        file,
        sample,
        query,
        out,
        figure,
    }))
}

fn read(c: &Request, tmp: &std::path::Path) -> Result<(String, String)> {
    let mut files = HashMap::new();
    let file = crate::plain::background_cmd::index(&c.file, c.sample, tmp, 0)?;
    let mut warning = mzlab_core::json::Out::default();
    if let Some(lost) = file.idx.source.get("lost") {
        warning.raw("warning: incomplete cascade, source.lost = ");
        mzlab_core::json::write_value(&mut warning, lost);
        warning.raw("\n");
    }
    files.insert(0, file);
    let items = [ItemMeta {
        slot: 0,
        label: String::new(),
        time: None,
        full: true,
    }];
    mzlab_core::maproute::map_route("/api/mapcascade", &items, &mut files, &c.query)?
        .map(|text| (text, warning.0))
        .ok_or_else(|| Error::new("err.request.badValue").with("name", "n"))
}

/// The figure written to `path` (SVG, or PNG by its extension) and the one-line answer.
fn figure_out(svg: &str, path: &std::path::Path) -> Outcome {
    let png = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"));
    let bytes = if png {
        crate::msn_png::png(svg)
    } else {
        Ok(svg.as_bytes().to_vec())
    };
    let bytes = match bytes {
        Ok(b) => b,
        Err(e) => return crate::sample_select::fail(&e),
    };
    let mut o = crate::emit(bytes.clone(), &Some(path.to_path_buf()));
    if o.code == 0 {
        use mzlab_core::json::Value;
        let a = mzlab_core::jsonb::Obj::new()
            .put("figure", Value::Str(path.display().to_string()))
            .put("format", Value::Str(if png { "png" } else { "svg" }.into()))
            .i("bytes", bytes.len() as i64)
            .done();
        o.stdout = (mzlab_core::jsonb::write(&a) + "\n").into_bytes();
    }
    o
}

pub fn run(args: Vec<String>) -> Outcome {
    let c = match parse(args) {
        Ok(Some(a)) => a,
        Ok(None) => return Outcome::ok(format!("{HELP}\n").into_bytes()),
        Err(e) => return Outcome::fail(&e),
    };
    if !c.file.exists() {
        let e = Error::new("err.session.fileNotFound").with("name", c.file.display());
        return Outcome::fail_error(&e).with_hint("check the path");
    }
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let k = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("mzlab-cli-{}-cascade{k}", std::process::id()));
    let mut folder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        folder.mode(0o700);
    }
    if let Err(e) = folder.create(&tmp) {
        return crate::sample_select::fail(&Error::new("err.file.index").with("detail", e));
    }
    let r = read(&c, &tmp);
    let _ = std::fs::remove_dir_all(&tmp);
    match r {
        Err(e) => crate::sample_select::fail(&e),
        Ok((t, warning)) => {
            let mut o = match &c.figure {
                Some(path) => figure_out(&t, path),
                None => crate::emit(t + "\n", &c.out),
            };
            o.stderr += &warning;
            if o.code == 0 && c.sample.is_none() {
                o.stderr += &crate::sample_select::members::first_hint(&c.file, "trace cascade");
            }
            o
        }
    }
}

#[cfg(test)]
#[path = "cascade_cmd_tests.rs"]
mod tests;
