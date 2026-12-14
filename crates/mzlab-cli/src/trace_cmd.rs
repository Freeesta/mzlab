//! `mzlab-cli trace chrom`: any trace of a file as `trace/1` JSON or a `rt_min,intensity` CSV (what `peak-*` read). `chrom` serves every channel `file channels`
//! lists (TIC, BPC, scan types, SRM/SIM transitions, UV, analog) with the answers of the page's `api/chrom` and `api/mrm`; `trace xic` (trace_xic.rs) is `api/xic`.
//! The number tokens are the route's own, so the points are the bytes the site draws.

#[path = "trace_cap.rs"]
pub(crate) mod cap;

use std::path::PathBuf;

use mzlab_core::channels::{Famiglia, Source};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::Out;
use mzlab_core::routes::Query;

use crate::extract::{self, Parsed, Sample};
use crate::Outcome;
use cap::Cap;

pub const HELP_CHROM: &str = "mzlab-cli trace chrom: the trace of a channel of a file as JSON (trace/1) or CSV (rt_min,intensity).

usage: mzlab-cli trace chrom FILE --id ID [--sample ID] [--rt A,B] [--n N | --whole] [--background SPEC] [--format json|csv] [--out PATH]

  FILE        an mzML, or any single file the app reads (.raw, mzXML, .wiff, ...)
  --id ID     a channel `file channels` lists: tic, bpc, ms:<key>, dd:<level>, srm:<q1>><q3>[@ce], uv:twc, uv:<nm>±<bw>, an:<i>; uv:auto answers the XWC band
              proposed from the DAD matrix (uvband/1) instead of a trace; an id the file does not have: exit 5
  --sample ID the sample of a file with several (.wiff); default the first, the others are named on the standard error
  --rt A,B    keep the points with A <= rt <= B (minutes); for uv:auto the window the band is proposed in
  --n N       at most about 2N points: the lowest and the highest of N equal intervals, after --rt (the analog route's own reduction);
              default N = 2000 for the JSON answer (a trace of up to 4000 points stays whole); the CSV, the input of the `peak` commands, stays whole; the evidence logs it (thinning: points kept and dropped, cap default)
  --whole     every point, no cap (the answer can be large: an SRM channel of 20000 points is about 250 KB); not with --n
  --format F  json (default) or csv with the header rt_min,intensity, the input of every `peak` command
  --background SPEC  background of the Data view taken off the whole trace before --rt: auto[:w=MIN,zd=MIN] | mean:A-B | median:A-B | line:A-B,C-D; not for uv:auto
  --out PATH  write there instead of the standard output

Many traces or files: `peak table FILE... --auto` (every channel of every file, one call), `peak table --traces A.json --traces B.json --auto`
(the trace xic answers of many files) or the Flow step chrom.transitions (a target list of SIM ions / SRM transitions with S/N); never one call per trace.";

/// A trace the way a route gives it, plus what produced it.
pub(crate) struct Answer {
    /// `{"rt":[..],"y":[..]}` (or the band of `uv:auto`).
    pub(crate) text: String,
    pub(crate) y_unit: String,
    /// The members of `evidence`, no braces.
    pub(crate) evidence: String,
    pub(crate) schema: &'static str,
}

pub(crate) fn tail(file: &str, s: &Sample) -> String {
    let sample = s.sample.map_or("null".to_string(), |i| i.to_string());
    format!("\"file\":{},\"sample\":{sample}", extract::jstr(file))
}

/// What `--n` did to the points of the window: (max points per extreme, points before, points kept).
pub(crate) type Thinning = (usize, usize, usize);

/// The document or CSV of `a` inside `win`, with the ion-scale tokens of the trace (`trace xic --ions`, the `ions` of `/api/xicions`, one per point of the answer): they are cut by the
/// same window as the points and written as the `ions` member after `points`, or as a third CSV column. With `thin` it keeps the points `reduce_minmax` keeps
/// (the route's tokens, unchanged) and logs it in the evidence.
pub(crate) fn render_thin(
    a: Answer,
    s: &Sample,
    win: Option<(f64, f64)>,
    csv: bool,
    id: &str,
    ions: Option<&[&str]>,
    cap: Cap,
) -> Result<(String, Option<Thinning>, usize)> {
    if a.schema == "uvband/1" {
        if csv {
            // the band is a document of its own (uvband/1): no rt,intensity table to print
            return Err(Error::new("err.cli.format.csvNotUvAuto"));
        }
        let doc = format!(
            "{{\"schema\":\"uvband/1\",\"id\":{},{},{},{}}}",
            extract::jstr(id),
            tail(&s.name, s),
            format_args!("\"evidence\":{{{}}}", a.evidence),
            &a.text[1..a.text.len() - 1]
        );
        return Ok((doc, None, 0));
    }
    let bad = || Error::new("error.badIndex");
    let x = extract::tokens(&a.text, "rt")
        .or_else(|| extract::tokens(&a.text, "t"))
        .ok_or_else(bad)?;
    let y = extract::tokens(&a.text, "y").ok_or_else(bad)?;
    let mut pts = extract::pairs(&x, &y, win);
    let mut cut: Vec<&str> = match ions {
        // a trace and its ions are one question: a length that differs is a broken answer, not a trace to print
        Some(i) if i.len() != x.len() => return Err(bad()),
        Some(i) => extract::pairs(&x, i, win).iter().map(|p| p.1).collect(),
        None => Vec::new(),
    };
    let before = pts.len();
    let mut thinning = cap.n().map(|n| thin_points(&mut pts, &mut cut, n));
    // the default cap says nothing about a trace it left whole
    if cap.quiet_if_whole() && thinning.is_some_and(|(_, b, k)| b == k) {
        thinning = None;
    }
    if csv {
        let doc = csv_text(&pts, ions.map(|_| cut.as_slice()));
        return Ok((doc, thinning, before));
    }
    let head = format!(
        "\"id\":{},{},\"x_unit\":\"min\",\"y_unit\":{}",
        extract::jstr(id),
        tail(&s.name, s),
        extract::jstr(&a.y_unit)
    );
    let window = win.map_or("null".to_string(), |(l, h)| {
        format!("[{},{}]", extract::jnum(l), extract::jnum(h))
    });
    // the thinning member exists when --n was given or the default cap dropped points, so a whole trace keeps its bytes
    let thinned = thinning.map_or(String::new(), |(n, b, k)| {
        let by = if cap == Cap::Default { ",\"cap\":\"default\"" } else { "" };
        format!(",\"thinning\":{{\"max_points_per_extreme\":{n},\"points_before\":{b},\"points_kept\":{k},\"points_dropped\":{}{by}}}", b - k)
    });
    let ev = format!(
        "\"evidence\":{{{},\"points_in_source\":{},\"rt_window_min\":{window}{thinned}}}",
        a.evidence,
        x.len()
    );
    // the ions array follows the points; it goes in the tail, so a trace without the opt-in keeps its bytes
    let tail = if ions.is_some() {
        format!("\"ions\":[{}],{ev}", cut.join(","))
    } else {
        ev
    };
    Ok((
        extract::points_doc(a.schema, &head, &pts, &tail),
        thinning,
        before,
    ))
}

fn rounded_trace(t: &[f64], y: &[f64]) -> String {
    let mut o = Out::default();
    o.raw("{\"rt\":")
        .rounded(t, 4)
        .raw(",\"y\":")
        .rounded(y, 1)
        .raw("}");
    o.0
}

fn family_ev(source: &str, id: &str, extra: &str) -> String {
    format!(
        "\"source\":{},\"channel\":{}{extra}",
        extract::jstr(source),
        extract::jstr(id)
    )
}

/// A UV or analog channel (`uv:*`, `an:*`): its trace from the mzML, or the band `uv:auto` proposes.
fn uv_answer(s: &mut Sample, id: &str, n: i64, win: Option<(f64, f64)>) -> Result<Answer> {
    // Only matrix reads use the original file. TWC and analog offsets address the shell.
    use mzlab_core::channels_uv::{read_id, Reading};
    let m = match read_id(id) {
        Some(Reading::Nm(..) | Reading::Auto) => s.optical.as_mut().unwrap_or(&mut s.mzml),
        _ => &mut s.mzml,
    };
    if id == "uv:auto" {
        let text = match win {
            Some((a, b)) => mzlab_core::channels_uv::spettro(m, id, a, b)?,
            None => mzlab_core::channels_uv::trace(m, &s.chroms, id, n)?,
        };
        return Ok(Answer {
            text,
            y_unit: String::new(),
            evidence: family_ev("mzml:uv", id, ""),
            schema: "uvband/1",
        });
    }
    let text = mzlab_core::channels_uv::trace(m, &s.chroms, id, n)?;
    // the analog route names its unit (bar, psi, ...); a UV trace is in mAU
    let y_unit = mzlab_core::json::parse(text.as_bytes())
        .ok()
        .and_then(|v| v.get("unit").and_then(|u| u.str().map(String::from)))
        .unwrap_or_else(|| {
            if id.starts_with("an:") {
                "counts".into()
            } else {
                "mAU".into()
            }
        });
    Ok(Answer {
        text,
        y_unit,
        evidence: family_ev(
            "mzml:uv-analog",
            id,
            &format!(",\"max_points_per_extreme\":{n}"),
        ),
        schema: "trace/1",
    })
}

/// The sum of the SRM traces by time (what `file channels` calls `tic` for a file with no TIC of its own).
fn srm_sum(s: &mut Sample) -> Result<(Vec<f64>, Vec<f64>)> {
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for ch in s.chroms.clone().iter().filter(|x| x.kind == "srm") {
        let (t, y) = s.mzml.chromatogram(ch)?;
        pts.extend(t.into_iter().zip(y));
    }
    pts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut sum: Vec<(f64, f64)> = Vec::new();
    for (t, y) in pts {
        match sum.last_mut() {
            Some(l) if l.0 == t => l.1 += y,
            _ => sum.push((t, y)),
        }
    }
    Ok(sum.into_iter().unzip())
}

/// The trace of channel `id`: the route of the page for scan channels, the chromatogram of the mzML for transitions, UV and analog channels.
fn chrom_answer(s: &mut Sample, id: &str, n: i64, win: Option<(f64, f64)>) -> Result<Answer> {
    if mzlab_core::channels_uv::read_id(id).is_some() {
        return uv_answer(s, id, n, win);
    }
    let channels = s.routes.canali();
    let unknown = || channels.unknown(id);
    let c = channels.v[channels.find(id).ok_or_else(unknown)?].clone();
    let meta = format!(
        ",\"family\":{},\"label\":{},\"ms_level\":{},\"polarity\":{}",
        extract::jstr(c.famiglia.name()),
        extract::jstr(&c.label),
        c.livello,
        c.pol
    );
    let counts = "counts".to_string();
    match (c.famiglia, &c.source) {
        (_, Source::Cromatogramma(i)) => {
            let ch = s
                .chroms
                .iter()
                .find(|x| x.index as i64 == *i)
                .ok_or_else(unknown)?
                .clone();
            let (t, y) = s.mzml.chromatogram(&ch)?;
            Ok(Answer {
                text: rounded_trace(&t, &y),
                y_unit: counts,
                evidence: family_ev("mzml:chromatogram", id, &meta),
                schema: "trace/1",
            })
        }
        (_, Source::Somma) => {
            let (t, y) = srm_sum(s)?;
            Ok(Answer {
                text: rounded_trace(&t, &y),
                y_unit: counts,
                evidence: family_ev("sum:srm", id, &meta),
                schema: "trace/1",
            })
        }
        _ => {
            let kind = if c.famiglia == Famiglia::Bpc {
                "bpc"
            } else {
                "tic"
            };
            let q = Query(vec![
                ("channel".into(), id.into()),
                ("kind".into(), kind.into()),
            ]);
            let text = s.routes.handle("/api/chrom", &q)?.ok_or_else(unknown)?;
            let ev = format!(
                "{},\"route\":\"/api/chrom\",\"query\":{}",
                family_ev("route", id, &meta),
                extract::jstr(&format!("channel={id}&kind={kind}"))
            );
            Ok(Answer {
                text,
                y_unit: counts,
                evidence: ev,
                schema: "trace/1",
            })
        }
    }
}

/// Keeps the points (and their ions, when there are any) that `reduce_minmax` keeps out of `pts`: the route's tokens, unchanged.
fn thin_points(pts: &mut Vec<(&str, &str)>, cut: &mut Vec<&str>, n: usize) -> Thinning {
    let before = pts.len();
    let yv: Vec<f64> = pts
        .iter()
        .map(|p| p.1.parse().unwrap_or(f64::NAN))
        .collect();
    let keep = mzlab_core::analog::reduce_minmax_indices(before, &yv, n);
    if !cut.is_empty() {
        *cut = keep.iter().map(|&k| cut[k]).collect();
    }
    *pts = keep.iter().map(|&k| pts[k]).collect();
    (n, before, pts.len())
}

/// The CSV of a trace: `rt_min,intensity`, plus `ions` with the ion-scale tokens.
fn csv_text(pts: &[(&str, &str)], ions: Option<&[&str]>) -> String {
    let Some(cut) = ions else {
        return extract::points_csv("rt_min", "intensity", pts);
    };
    let mut t = String::from("rt_min,intensity,ions\n");
    for (p, i) in pts.iter().zip(cut) {
        t += &format!("{},{},{i}\n", p.0, p.1);
    }
    t
}

/// The stderr line of a cap that dropped points (`--n`, or the default cap); `what` names the command. A whole trace says nothing.
pub(crate) fn thinning_note(what: &str, cap: Cap, done: Option<Thinning>) -> String {
    done.map_or(String::new(), |(n, b, k)| {
        cap::dropped_line(what, cap, n, b, k)
    })
}

pub(crate) fn finish(r: Result<(String, String)>, out: &Option<PathBuf>) -> Outcome {
    match r {
        Err(e) => crate::sample_select::fail(&e),
        Ok((t, note)) => {
            let mut o = crate::emit(t, out);
            if o.code == 0 {
                o.stderr = note;
            }
            o
        }
    }
}

/// `--n N`: a whole number of 1 or more, or absent.
pub(crate) fn n_flag(p: &Parsed) -> std::result::Result<Option<usize>, String> {
    match p.num("--n")? {
        Some(v) if v < 1.0 => Err("--n needs a whole number of 1 or more".into()),
        v => Ok(v.map(|v| v as usize)),
    }
}

pub(crate) fn one_file(p: &Parsed, what: &str) -> std::result::Result<PathBuf, String> {
    match p.pos.as_slice() {
        [f] => Ok(PathBuf::from(f)),
        [] => Err(format!("{what} needs a file")),
        _ => Err(format!("{what} takes one file")),
    }
}

pub fn chrom(args: Vec<String>) -> Outcome {
    let go = || -> std::result::Result<_, String> {
        let Some(p) = extract::parse(
            args,
            &[
                "--id",
                "--sample",
                "--rt",
                "--n",
                "--format",
                "--out",
                "--background",
            ],
            &["--whole"],
        )?
        else {
            return Ok(Err(HELP_CHROM));
        };
        let file = one_file(&p, "trace chrom")?;
        let id = p.get("--id").ok_or("trace chrom needs --id")?.to_string();
        // every trace is capped (--n N, default 2000 intervals); --whole keeps every point
        let thin = Cap::from_flags(&p)?;
        let bg = p
            .get("--background")
            .map(mzlab_core::trace_fondo_spec::parse_spec)
            .transpose()?;
        Ok(Ok((
            bg,
            p.sample(&file)?,
            p.window()?,
            p.csv()?,
            p.out(),
            file,
            id,
            thin,
        )))
    };
    let (bg, sample, win, csv, out, file, id, thin) = match go() {
        Ok(Ok(a)) => a,
        Ok(Err(h)) => return Outcome::ok(format!("{h}\n").into_bytes()),
        Err(e) => return Outcome::fail(&e),
    };
    finish(
        extract::with_tmp("trace", |tmp| {
            let mut s = extract::open_sample(&file, sample, tmp)?;
            let a = chrom_answer(&mut s, &id, thin.analog(), win)?;
            let a = crate::plain::background_flag::answer(a, bg.as_ref(), &id, &mut s.note)?;
            let (doc, done, _) = render_thin(a, &s, win, csv, &id, None, thin)?;
            Ok((
                doc,
                s.note.clone() + &thinning_note("trace chrom", thin, done),
            ))
        }),
        &out,
    )
}

/// `api/xic` of the page: the sum of the peaks within `tol` Da of `mz` in the scans of one level, by scan.
pub(crate) fn xic_answer(
    s: &mut Sample,
    mz: f64,
    tol: f64,
    level: u8,
    pol: Option<i8>,
    smooth: Option<usize>,
) -> Result<Answer> {
    s.routes.pol = pol;
    let text = match smooth {
        None => s.routes.xic(mz, tol, level)?,
        // the same route the site asks (`/api/xic` with `smooth`), so the bytes are the site's
        Some(k) => {
            let q = Query(vec![
                ("mz".into(), mz.to_string()),
                ("tol".into(), tol.to_string()),
                ("level".into(), level.to_string()),
                ("smooth".into(), k.to_string()),
            ]);
            s.routes
                .handle("/api/xic", &q)?
                .ok_or_else(|| Error::new("error.badIndex"))?
        }
    };
    Ok(xic_wrap(s, text, mz, tol, level, pol, smooth))
}

/// The answers of several ions at once (one pass over the peaks, `Routes::sweep_traces`): each is the text `xic_answer` gives for that ion alone.
pub(crate) fn xic_answers(
    s: &mut Sample,
    mzs: &[f64],
    tols: &[f64],
    level: u8,
    pol: Option<i8>,
    smooth: Option<usize>,
) -> Result<Vec<Answer>> {
    s.routes.pol = pol;
    let texts = s.routes.sweep_traces(mzs, tols, level, smooth)?;
    Ok(texts
        .into_iter()
        .zip(mzs.iter().zip(tols))
        .map(|(t, (&m, &tol))| xic_wrap(s, t, m, tol, level, pol, smooth))
        .collect())
}

fn xic_wrap(
    s: &Sample,
    text: String,
    mz: f64,
    tol: f64,
    level: u8,
    pol: Option<i8>,
    smooth: Option<usize>,
) -> Answer {
    let used = s
        .routes
        .idx
        .section_of(level, pol)
        .map_or(0, |si| s.routes.idx.sections[si].n_scans);
    let ev = format!(
        "\"route\":\"/api/xic\",\"mz\":{},\"tolerance_da\":{},\"ms_level\":{level},\"polarity\":{},\"scans_in_section\":{used}",
        extract::jnum(mz),
        extract::jnum(tol),
        pol.map_or("null".to_string(), |p| format!("\"{}\"", if p > 0 { "+" } else { "-" })),
    );
    let ev = match smooth {
        Some(k) => format!("{ev},\"smooth\":{k}"),
        None => ev,
    };
    Answer {
        text,
        y_unit: "counts".into(),
        evidence: ev,
        schema: "trace/1",
    }
}

#[cfg(test)]
#[path = "trace_tests.rs"]
mod tests;
