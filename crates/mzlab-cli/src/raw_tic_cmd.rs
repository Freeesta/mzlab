//! `mzlab-cli raw info FILE... --tic` (`raw-tic/1`, RAW-OPEN-PREVIEW): the TIC a file declares for its MS1 scans (every scan when none is MS1), without building
//! an index or hashing the file: a Thermo `.raw` from its scan index and scan events alone (`rawreader::early_tic`), any other file from its reader's
//! index (`readers::tic_ms1`). The same numbers the site and the app draw while a file loads (`early_tic` of the `thermo` module, `native_early_tic`).

use std::path::{Path, PathBuf};

use mzlab_core::error::Result;
use mzlab_core::json::Out;
use mzlab_core::rawreader::Which;
use mzlab_core::readers::{FileSet, Limits, Reader};

use crate::extract::{jstr, Parsed};
use crate::raw_cmd::{error_entry, name_of, prov_file, provenance, whole_run};
use crate::Outcome;

/// `--scan apex|K|@RT`: the scan at the first highest point of the TIC, number `K` of the index, or the one of the trace nearest to `RT` minutes.
fn which_of(v: &str) -> Option<Which> {
    if v == "apex" {
        return Some(Which::Apex);
    }
    if let Some(t) = v.strip_prefix('@') {
        return t
            .parse::<f64>()
            .ok()
            .filter(|t| t.is_finite())
            .map(Which::Rt);
    }
    v.parse::<usize>().ok().map(Which::K)
}

/// The reader of sample `id` (the first when `None`) and its position: no SHA-1 is read for it (`without_sha1`), the trace and the scan never use it.
fn reader(mut fs: FileSet, id: Option<u32>) -> Result<(Box<dyn Reader>, usize)> {
    mzlab_core::upload::without_sha1(&mut fs);
    let l = mzlab_lettori::open_sample(fs, &Limits::desktop(), id)?;
    let ids: Vec<u32> = l.samples().iter().map(|s| s.id).collect();
    let Some(id) = id else { return Ok((l, 0)) };
    mzlab_core::readers::selection::resolve(&ids, &[id])?;
    Ok((l, ids.iter().position(|&x| x == id).unwrap_or(0)))
}

/// The `scan` member of an entry: the head of `early_scan/1` with the points of the scan as `mz` and `intensity`.
fn scan_json(b: &[u8]) -> String {
    let n = b
        .get(..4)
        .map_or(0, |h| u32::from_le_bytes([h[0], h[1], h[2], h[3]]) as usize);
    let head = std::str::from_utf8(b.get(4..4 + n).unwrap_or_default()).unwrap_or("{}");
    let rest = b.get(4 + n..).unwrap_or_default();
    let vals: Vec<f64> = rest
        .chunks_exact(8)
        .map(|c| f64::from_le_bytes(c.try_into().unwrap_or([0; 8])))
        .collect();
    let (mz, int) = vals.split_at(vals.len() / 2);
    let mut o = Out::default();
    o.raw(head.strip_suffix('}').unwrap_or(head));
    o.raw(",\"mz\":")
        .floats(mz)
        .raw(",\"intensity\":")
        .floats(int)
        .raw("}");
    o.0
}

/// The entry of one file: where the trace comes from, and its points; with `which`, also that scan, read from the scan head when it can say it
/// (`rawreader::first`), else from the reader (`early_scan::bytes`): no index is built in either case.
fn one(f: &Path, sample: Option<u32>, which: Option<Which>) -> Result<String> {
    let mut fs = Some(crate::flow_set::file_set(f)?);
    let (mut source, mut scan_source) = ("scan_head", "scan_head");
    let mut held = None;
    let mut scan = None;
    let fast = match (sample, which, fs.as_mut()) {
        (None, Some(w), Some(set)) => mzlab_core::rawreader::first(set, w, &mut |_, _| {}),
        _ => None,
    };
    let (rt, tic) = if let Some(got) = fast {
        scan = got.scan;
        (got.rt, got.tic)
    } else if sample.is_some() || which.is_some() {
        // a sample asked by id, or a head that cannot say the trace: the reader's index
        source = "index";
        let (mut l, c) = reader(fs.take().unwrap_or_default(), sample)?;
        let t = mzlab_core::readers::tic_ms1(l.index(c)?);
        held = Some((l, c));
        t
    } else {
        mzlab_core::rawreader::early_tic_or_index(fs.take().unwrap_or_default(), 0, |fs| {
            source = "index";
            Ok(reader(fs, None)?.0)
        })?
    };
    if let (Some(w), None) = (which, &scan) {
        scan_source = "reader";
        let (mut l, c) = match held {
            Some(h) => h,
            None => reader(fs.take().unwrap_or_default(), sample)?,
        };
        let k = match w {
            Which::K(k) => Some(k),
            Which::Rt(t) => mzlab_core::early_scan::nearest(l.index(c)?, t),
            Which::Apex => mzlab_core::rawreader::apex(&rt, &tic)
                .and_then(|t| mzlab_core::early_scan::nearest(l.index(c).ok()?, t)),
        };
        let k = k.ok_or_else(|| mzlab_core::Error::new("err.scan.outside"))?;
        scan = Some(mzlab_core::early_scan::bytes(&mut *l, c, k)?);
    }
    let mut o = Out::default();
    o.raw("{\"file\":").str(&name_of(f)).raw(",\"sample\":");
    o.raw(&sample.map_or("null".into(), |i| i.to_string()));
    o.raw(",\"source\":").str(source).raw(",\"n_points\":");
    o.int(rt.len() as i64).raw(",\"rt_min\":").floats(&rt);
    o.raw(",\"tic\":").floats(&tic);
    if let Some(b) = scan {
        o.raw(",\"scan_source\":").str(scan_source);
        o.raw(",\"scan\":").raw(&scan_json(&b));
    }
    o.raw("}");
    Ok(o.0)
}

/// `raw info --tic`: the `raw-tic/1` document of `files` (already checked present). `--probe`, `--offset-ion` and `--dry-run` ask for an index: usage.
pub(crate) fn run(p: &Parsed, files: &[PathBuf], command: &[String]) -> Outcome {
    if ["--probe", "--offset-ion"]
        .iter()
        .any(|k| p.get(k).is_some())
        || p.flag("--dry-run")
    {
        return Outcome::fail(
            "--tic reads no index: it goes without --probe, --offset-ion and --dry-run",
        );
    }
    let which = match p.get("--scan") {
        None => None,
        Some(v) => match which_of(v) {
            Some(w) => Some(w),
            None => return Outcome::fail("--scan takes apex, a scan number K or @RT (minutes)"),
        },
    };
    let (mut entries, mut provs, mut notes, mut bad) =
        (Vec::new(), Vec::new(), String::new(), false);
    for f in files {
        let sample = match p.sample(f) {
            Ok(s) => s,
            Err(m) => return Outcome::fail(&m),
        };
        match one(f, sample, which) {
            Ok(e) => entries.push(e),
            Err(e) if whole_run(&e) => return crate::sample_select::fail(&e),
            Err(e) => {
                bad = true;
                notes += &format!("error: {}\n", crate::error_text::human_error(&e));
                entries.push(error_entry(f, &e, "raw info"));
            }
        }
        // the file is not hashed: that is the point of the command (the SHA-256 is `raw info`'s)
        let size = std::fs::metadata(f)
            .ok()
            .filter(|m| m.is_file())
            .map(|m| m.len());
        provs.push(prov_file(&name_of(f), "", size, sample));
    }
    let params = format!(
        "{{\"sample\":{},\"scan\":{}}}",
        p.get("--sample").map_or("null".into(), jstr),
        p.get("--scan").map_or("null".into(), jstr)
    );
    let text = format!(
        "{{\"schema\":\"raw-tic/1\",\"files\":[{}],{}}}\n",
        entries.join(","),
        provenance(command, &provs, &params, &[])
    );
    let mut o = crate::emit(text, &p.out());
    if o.code == 0 {
        o.stderr = notes;
        if bad {
            o.code = crate::exit::DATA;
        }
    }
    o
}
