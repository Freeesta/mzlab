//! `mzlab-cli raw info FILE... --tic` (`raw-tic/1`, RAW-OPEN-PREVIEW): the TIC a file declares for its MS1 scans (every scan when none is MS1), without building
//! an index or hashing the file: a Thermo `.raw` from its scan index and scan events alone (`rawreader::early_tic`), any other file from its reader's
//! index (`readers::tic_ms1`). The same numbers the site and the app draw while a file loads (`early_tic` of the `thermo` module, `native_early_tic`).

use std::path::{Path, PathBuf};

use mzlab_core::error::Result;
use mzlab_core::json::Out;
use mzlab_core::readers::Limits;

use crate::extract::{jstr, Parsed};
use crate::raw_cmd::{error_entry, name_of, prov_file, provenance, whole_run};
use crate::Outcome;

/// The entry of one file: where the trace comes from, and its points.
fn one(f: &Path, sample: Option<u32>) -> Result<String> {
    let fs = crate::flow_set::file_set(f)?;
    let mut source = "scan_head";
    let (rt, tic) = if let Some(id) = sample {
        // a sample asked by id: its position from the reader, then its index
        source = "index";
        let mut l = mzlab_lettori::open_sample(fs, &Limits::desktop(), Some(id))?;
        let ids: Vec<u32> = l.samples().iter().map(|s| s.id).collect();
        mzlab_core::readers::selection::resolve(&ids, &[id])?;
        let c = ids.iter().position(|&x| x == id).unwrap_or(0);
        mzlab_core::readers::tic_ms1(l.index(c)?)
    } else {
        mzlab_core::rawreader::early_tic_or_index(fs, 0, |fs| {
            source = "index";
            mzlab_lettori::open_sample(fs, &Limits::desktop(), None)
        })?
    };
    let mut o = Out::default();
    o.raw("{\"file\":").str(&name_of(f)).raw(",\"sample\":");
    o.raw(&sample.map_or("null".into(), |i| i.to_string()));
    o.raw(",\"source\":").str(source).raw(",\"n_points\":");
    o.int(rt.len() as i64).raw(",\"rt_min\":").floats(&rt);
    o.raw(",\"tic\":").floats(&tic).raw("}");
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
    let (mut entries, mut provs, mut notes, mut bad) =
        (Vec::new(), Vec::new(), String::new(), false);
    for f in files {
        let sample = match p.sample(f) {
            Ok(s) => s,
            Err(m) => return Outcome::fail(&m),
        };
        match one(f, sample) {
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
        "{{\"sample\":{}}}",
        p.get("--sample").map_or("null".into(), jstr)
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
