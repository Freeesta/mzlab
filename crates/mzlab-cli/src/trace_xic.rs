//! `mzlab-cli trace xic`: the extracted ion chromatogram of one m/z (`trace/1`, `rt_min,intensity`) or of a list of m/z (`trace-set/1`, a wide CSV).
//! Every trace is the page's `api/xic` answer for that m/z, so the points are the bytes the site draws; `--smooth` is the engine's 1-2-1 / 1-4-6-4-1
//! filter (`peak1d::smooth`) and `--dry-run` names what would be extracted without opening the file's data.

use mzlab_core::error::{Error, Result};
use mzlab_core::mzcal::{Offset, Spec};

use crate::extract::{self, Parsed};
use crate::trace_cmd::{self, Answer};
use ions::IonAsk;
#[path = "trace_xic_ions.rs"]
mod ions;
use crate::Outcome;

pub const HELP_XIC: &str = "mzlab-cli trace xic: the extracted ion chromatogram of one m/z or of a list, as JSON (trace/1, trace-set/1) or CSV, the answers of the page's api/xic.

usage: mzlab-cli trace xic FILE (--mz M[,M...] | --sweep LO:HI:STEP) [--ppm P | --da D | --tol P[ppm]|D[da]] [--smooth 3|5] [--rt A,B] [--ms-level N] [--polarity +|-]
                           [--mz-offset DA|auto:MZ[@RT]] [--background SPEC] [--sample ID] [--format json|csv] [--out PATH] [--dry-run]
                           [--ions [--scan-type ems|epi|q1|sim|other] [--set fill_ms|dwell_ms|scan_s|step_da|mass_lo|mass_hi=V...]]

  --mz LIST   the ions' m/z, one or several separated by commas; one gives trace/1, several give trace-set/1 (a trace/1 per ion, in the order given)
  --sweep S   LO:HI:STEP, the centres LO+i*STEP (at most 20000): the bytes of --mz with that list, in one call; --tol defaults to STEP/2 da
  --ppm P     half-window in ppm of each m/z; --da D half-window in Da; --tol P ppm or D da (a suffix ppm or da is required); one of the three (required with --mz)
  --smooth K  smooth every trace with the engine's filter before the window is cut: 3 (1-2-1) or 5 (1-4-6-4-1); the evidence names it
  --rt A,B    keep the points with A <= rt <= B (minutes)
  --ms-level N the level of the scans summed (default 1)
  --polarity  the + or - part of a mixed-polarity file (a file with no such part gives an empty trace, counted in the evidence)
  --mz-offset the instrument's m/z offset (observed - true, |DA| <= 0.6): windows centre on M + offset and the trace reports M; auto:MZ[@RT] measures it per file on that ion
  --background SPEC  the background of the Data view taken off each whole trace before --rt: auto[:w=MIN,zd=MIN] | mean:A-B | median:A-B | line:A-B,C-D; evidence.background and stderr say what it found; not with --ions
  --sample ID the sample of a file with several (.wiff); default the first
  --format F  json (default) or csv: rt_min,intensity for one m/z, rt_min then one xic:<mz> column per ion for several (they share the scans)
  --out PATH  write there instead of the standard output
  --ions      opt-in second scale: each trace gets the member \"ions\" (CSV: column ions, or ions:<mz> after xic:<mz>), ions = cps x the seconds one point accumulates
              ions (fill_ms ems/epi, dwell_ms sim, scan_s*step_da/(mass_hi-mass_lo) q1; else 1 / the ion quantum of the data); evidence.ion_scale and ion_scale_choice say where
              it came from, stderr too; --scan-type names the scan type (else read from the scans), --set the method values (a transition dwell is read from method/1); no factor: cps only
  --dry-run   print the extraction that would run (xicplan/1: ions, window in Da, level, smoothing, sweep) and read nothing (auto: only the data of the estimate); a missing file is still exit 4

One call per file answers every ion of a list (--mz M1,M2,... or --sweep), never one call per ion; their peaks in every file in one call:
`peak table --traces A.json --traces B.json --auto` on the --out of each file. A target list of SIM ions / SRM transitions: the Flow step chrom.transitions.";

/// Most ions one call extracts (each one reads the section once).
const MAX_IONS: usize = 500;

struct Job {
    file: std::path::PathBuf,
    sample: Option<u32>,
    win: Option<(f64, f64)>,
    csv: bool,
    out: Option<std::path::PathBuf>,
    mz: Vec<f64>,
    /// Half-window in ppm (`Some`) or Da (`None`, with `da`).
    ppm: Option<f64>,
    da: f64,
    level: u8,
    pol: Option<i8>,
    smooth: Option<usize>,
    dry: bool,
    /// `--sweep` as `(lo, hi, step)` and whether the half-window is the default STEP/2.
    sweep: Option<((f64, f64, f64), bool)>,
    off: mzlab_core::mzcal::Spec,
    ions: Option<IonAsk>,
    bg: Option<mzlab_core::trace_fondo::Fondo>,
}

impl Job {
    /// The stderr line when `--sweep` took the half-window itself.
    fn default_note(&self) -> String {
        match self.sweep {
            Some((_, true)) => format!(
                "note: --tol defaults to STEP/2 = {} Da\n",
                extract::jnum(self.da)
            ),
            _ => String::new(),
        }
    }

    /// Half-window in Da of `mz`.
    fn tol(&self, mz: f64) -> f64 {
        self.ppm.map_or(self.da, |p| mz * p * 1e-6)
    }
}

/// `--ppm`, `--da` or `--tol`: exactly one, positive; `(ppm, da)`.
fn tolerance(p: &Parsed) -> std::result::Result<(Option<f64>, f64), String> {
    let tol = match p.get("--tol") {
        None => None,
        Some(t) => {
            let low = t.to_lowercase();
            let (num, ppm) = match (low.strip_suffix("ppm"), low.strip_suffix("da")) {
                (Some(n), _) => (n, true),
                (_, Some(n)) => (n, false),
                _ => return Err("--tol needs a unit: 10ppm or 0.2da".into()),
            };
            let v = num
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or("--tol needs a number and a unit: 10ppm or 0.2da")?;
            Some((v, ppm))
        }
    };
    match (p.num("--ppm")?, p.num("--da")?, tol) {
        (None, None, None) => Err("trace xic needs --ppm, --da or --tol".into()),
        (Some(ppm), None, None) | (None, None, Some((ppm, true))) if ppm > 0.0 => {
            Ok((Some(ppm), 0.0))
        }
        (None, Some(da), None) | (None, None, Some((da, false))) if da > 0.0 => Ok((None, da)),
        (a, b, c) if u8::from(a.is_some()) + u8::from(b.is_some()) + u8::from(c.is_some()) > 1 => {
            Err("give one of --ppm, --da, --tol".into())
        }
        _ => Err("the tolerance needs a positive number".into()),
    }
}

/// `--sweep` as `((lo, hi, step), centres)`; `--mz` and `--sweep` are one or the other.
#[allow(clippy::type_complexity)]
fn sweep(p: &Parsed) -> std::result::Result<Option<((f64, f64, f64), Vec<f64>)>, String> {
    let Some(spec) = p.get("--sweep") else {
        return Ok(None);
    };
    let centres = mzlab_core::routes_sweep::parse_sweep(spec).map_err(|e| {
        e.params
            .iter()
            .fold(e.key.to_string(), |a, (k, v)| format!("{a} {k}={v}"))
    })?;
    let n: Vec<f64> = spec
        .split(':')
        .filter_map(|t| t.trim().parse().ok())
        .collect();
    Ok(Some(((n[0], n[1], n[2]), centres)))
}

/// `--mz`: one or more positive numbers, no repeats.
fn ions(p: &Parsed) -> std::result::Result<Vec<f64>, String> {
    let list = p.get("--mz").ok_or("trace xic needs --mz")?;
    let mut mz: Vec<f64> = Vec::new();
    for w in list.split(',') {
        let v = w
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v > 0.0)
            .ok_or(format!(
                "--mz needs positive numbers separated by commas, not \"{w}\""
            ))?;
        if mz.contains(&v) {
            return Err(format!("--mz lists {v} twice"));
        }
        mz.push(v);
    }
    if mz.len() > MAX_IONS {
        return Err(format!("--mz takes at most {MAX_IONS} ions"));
    }
    Ok(mz)
}

fn job(args: Vec<String>) -> std::result::Result<std::result::Result<Job, &'static str>, String> {
    let Some(p) = extract::parse(
        args,
        &[
            "--mz",
            "--sweep",
            "--ppm",
            "--da",
            "--tol",
            "--smooth",
            "--rt",
            "--ms-level",
            "--polarity",
            "--mz-offset",
            "--sample",
            "--format",
            "--out",
            "--scan-type",
            "--set",
            "--background",
        ],
        &["--dry-run", "--ions"],
    )?
    else {
        return Ok(Err(HELP_XIC));
    };
    let file = trace_cmd::one_file(&p, "trace xic")?;
    if p.get("--mz").is_some() == p.get("--sweep").is_some() {
        return Err("err.xic.sweep.mz".into());
    }
    let sw = sweep(&p)?;
    let (mz, ppm, da, sweep) = match sw {
        None => {
            let (ppm, da) = tolerance(&p)?;
            (ions(&p)?, ppm, da, None)
        }
        Some((spec, centres)) => {
            let given = ["--ppm", "--da", "--tol"]
                .iter()
                .any(|f| p.get(f).is_some());
            let (ppm, da) = if given {
                tolerance(&p)?
            } else {
                (None, spec.2 / 2.0)
            };
            (centres, ppm, da, Some((spec, !given)))
        }
    };
    let pol = match p.get("--polarity") {
        None => None,
        Some("+") => Some(1),
        Some("-") => Some(-1),
        Some(_) => return Err("--polarity takes + or -".into()),
    };
    let smooth = match p.get("--smooth") {
        None => None,
        Some("3") => Some(3),
        Some("5") => Some(5),
        Some(_) => return Err("--smooth takes 3 or 5".into()),
    };
    let ions = ions::parse_flags(&p)?;
    let bg = p.get("--background").map(mzlab_core::trace_fondo_spec::parse_spec).transpose()?;
    if bg.is_some() && ions.is_some() {
        return Err("--background changes the intensities, --ions scales the raw ones: use one".into());
    }
    Ok(Ok(Job {
        bg,
        ions,
        sample: p.sample(&file)?,
        win: p.window()?,
        csv: p.csv()?,
        out: p.out(),
        file,
        mz,
        ppm,
        da,
        level: p.level()?,
        pol,
        smooth,
        dry: p.flag("--dry-run"),
        sweep,
        off: crate::mz_offset::flag(&p)?,
    }))
}

/// Why a trace has no signal (`None` when it has some): the section holds no scan of that level and polarity, the ion is absent, or the window cut it all.
fn emptiness(a: &Answer, win: Option<(f64, f64)>) -> Result<Option<&'static str>> {
    let bad = || Error::new("error.badIndex");
    let x = extract::tokens(&a.text, "rt").ok_or_else(bad)?;
    let y = extract::tokens(&a.text, "y").ok_or_else(bad)?;
    if x.is_empty() {
        return Ok(Some("no_scans_in_section"));
    }
    let seen = |t: &&str| !t.parse::<f64>().is_ok_and(|v| v == 0.0);
    if !y.iter().any(seen) {
        return Ok(Some("no_signal"));
    }
    let kept = extract::pairs(&x, &y, win);
    Ok(kept.iter().all(|p| !seen(&p.1)).then_some("outside_window"))
}

/// The `xicplan/1` document: what the run would extract.
fn plan(j: &Job, off: &mzlab_core::mzcal::Offset) -> String {
    let num = extract::jnum;
    let list =
        j.mz.iter()
            .map(|&m| {
                format!(
                    "{{\"id\":{},\"mz\":{},\"tolerance_da\":{},\"tolerance_ppm\":{}}}",
                    extract::jstr(&format!("xic:{}", num(m))),
                    num(m),
                    num(j.tol(m)),
                    j.ppm.map_or("null".to_string(), num)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
    let name = j
        .file
        .file_name()
        .map_or(String::new(), |n| n.to_string_lossy().into_owned());
    let win = j.win.map_or("null".to_string(), |(l, h)| {
        format!("[{},{}]", num(l), num(h))
    });
    let sweep = j.sweep.map_or(String::new(), |((lo, hi, step), dflt)| {
        format!(
            ",\"sweep\":{{\"lo\":{},\"hi\":{},\"step\":{},\"n\":{},\"tol_default\":{dflt}}},\"matrix_bytes_per_scan\":{}",
            num(lo),
            num(hi),
            num(step),
            j.mz.len(),
            j.mz.len() * 8
        )
    });
    let ions = j.ions.as_ref().map_or(String::new(), |i| {
        let mut o = mzlab_core::json::Out::default();
        crate::raw_xic_ions::member(&mut o, i);
        o.0
    });
    format!(
        "{{\"schema\":\"xicplan/1\",\"dry_run\":true,\"file\":{},\"sample\":{},\"ms_level\":{},\"polarity\":{},\"smooth\":{},\"rt_window_min\":{win},\"format\":\"{}\",\"output\":{},\"n_traces\":{}{sweep}{}{}{ions},\"traces\":[{list}]}}",
        extract::jstr(&name),
        j.sample.map_or("null".to_string(), |s| s.to_string()),
        j.level,
        j.pol.map_or("null".to_string(), |p| format!("\"{}\"", if p > 0 { "+" } else { "-" })),
        j.smooth.map_or("null".to_string(), |k| k.to_string()),
        if j.csv { "csv" } else { "json" },
        j.out
            .as_ref()
            .map_or("null".to_string(), |p| extract::jstr(&p.to_string_lossy())),
        j.mz.len(),
        if off.members().is_empty() { "" } else { "," },
        off.members()
    )
}

/// The wide CSV of several traces that share their scans: `rt_min,xic:<mz>,...`. The cells are the route's number tokens, borrowed and pushed
/// once each (no per-cell allocation: a list of 275 ions over 2400 scans is 660 000 cells).
fn wide_csv(docs: &[(String, Vec<(&str, &str)>)]) -> Result<String> {
    let bad = || Error::new("error.badIndex");
    let first = &docs.first().ok_or_else(bad)?.1;
    let mut s = String::from("rt_min");
    for (id, pts) in docs {
        if pts.len() != first.len() || pts.iter().zip(first).any(|(a, b)| a.0 != b.0) {
            return Err(bad());
        }
        s.push(',');
        s.push_str(id);
    }
    s.push('\n');
    let cells: usize = docs
        .iter()
        .map(|(_, p)| p.iter().map(|c| c.1.len() + 1).sum::<usize>())
        .sum();
    s.reserve(cells + first.iter().map(|c| c.0.len() + 1).sum::<usize>());
    for (i, row) in first.iter().enumerate() {
        s.push_str(row.0);
        for (_, pts) in docs {
            s.push(',');
            s.push_str(pts[i].1);
        }
        s.push('\n');
    }
    Ok(s)
}

/// The one document of a run: the trace, the set or the wide CSV of the answers, with the ions of the opt-in beside each trace.
fn assemble(
    j: &Job,
    s: &extract::Sample,
    mut answers: Vec<(f64, Answer)>,
    split: Option<&ions::Split>,
) -> Result<String> {
    let id = |mz: f64| format!("xic:{}", extract::jnum(mz));
    // the ions of trace k, absent without `--ions` or without a factor
    let ions_of = |k: usize| split.and_then(|sp| sp.ions[k].as_deref());
    let text = match (answers.len(), j.csv) {
        (1, _) => {
            let (mz, a) = answers.remove(0);
            trace_cmd::render_with(a, s, j.win, j.csv, &id(mz), ions_of(0))?
        }
        (_, false) => {
            let mut docs = Vec::new();
            for (k, (mz, a)) in answers.into_iter().enumerate() {
                let d = trace_cmd::render_with(a, s, j.win, false, &id(mz), ions_of(k))?;
                docs.push(d);
            }
            format!(
                "{{\"schema\":\"trace-set/1\",{},\"n_traces\":{},\"traces\":[{}]}}",
                trace_cmd::tail(&s.name, s),
                docs.len(),
                docs.join(",")
            )
        }
        (_, true) => {
            let mut cols = Vec::new();
            for (k, (mz, a)) in answers.iter().enumerate() {
                let x = extract::tokens(&a.text, "rt").ok_or(Error::new("error.badIndex"))?;
                let y = extract::tokens(&a.text, "y").ok_or(Error::new("error.badIndex"))?;
                cols.push((id(*mz), extract::pairs(&x, &y, j.win)));
                if let Some(i) = ions_of(k) {
                    if i.len() != x.len() {
                        return Err(Error::new("error.badIndex"));
                    }
                    cols.push((
                        format!("ions:{}", extract::jnum(*mz)),
                        extract::pairs(&x, i, j.win),
                    ));
                }
            }
            wide_csv(&cols)?
        }
    };
    Ok(text)
}

/// The documents of a run: one extraction of every ion (one call for a sweep), each with its evidence, then the one document, the set or the wide CSV.
fn run(j: &Job, tmp: &std::path::Path) -> Result<(String, String)> {
    let mut s = extract::open_sample(&j.file, j.sample, tmp)?;
    s.note += &j.default_note();
    let off = j.off.resolve(&mut s.routes.idx, j.pol)?;
    s.note += &crate::mz_offset::lines(&s.name, &off);
    s.routes.mz_off = off.da;
    let mut answers = Vec::new();
    let tols: Vec<f64> = j.mz.iter().map(|&m| j.tol(m)).collect();
    // `--sweep` is one call for the whole matrix (`Routes::xic_sweep`); a list is one extraction per ion, as the page asks them (the sweep is not
    // faster per call in-process, so a list does not pay its memory check)
    let mut found = if j.sweep.is_some() {
        trace_cmd::xic_answers(&mut s, &j.mz, &tols, j.level, j.pol, j.smooth)?
    } else {
        let mut v = Vec::with_capacity(j.mz.len());
        for (&mz, &tol) in j.mz.iter().zip(&tols) {
            v.push(trace_cmd::xic_answer(
                &mut s, mz, tol, j.level, j.pol, j.smooth,
            )?);
        }
        v
    }
    .into_iter();
    let asked = match &j.ions {
        Some(i) => Some(ions::ask(
            &mut s, &j.mz, &tols, j.level, j.pol, j.smooth, i,
        )?),
        None => None,
    };
    let split = asked.as_ref().map(|(t, _)| ions::split(t)).transpose()?;
    if let Some(sp) = &split {
        s.note += &ions::note(sp);
    }
    for &mz in &j.mz {
        let id = format!("xic:{}", extract::jnum(mz));
        let mut a = found.next().ok_or(Error::new("error.badIndex"))?;
        if let Some(p) = j.ppm {
            a.evidence += &format!(",\"tolerance_ppm\":{}", extract::jnum(p));
        }
        if !off.members().is_empty() {
            a.evidence += &format!(",{}", off.members());
        }
        if let (Some(sp), Some((_, log))) = (&split, &asked) {
            a.evidence += &ions::evidence(sp, log);
        }
        if let Some(why) = emptiness(&a, j.win)? {
            a.evidence += &format!(",\"empty\":true,\"empty_reason\":\"{why}\"");
            s.note += &format!(
                "note: xic:{} is empty ({}); exit 0, the trace is all zero or absent\n",
                extract::jnum(mz),
                why.replace('_', " ")
            );
            // a systematic shift of the m/z axis looks like an absent ion: name the flag that measures and corrects it
            if off.da == 0.0 && off.auto.is_none() {
                s.note += &format!("hint: {}\n", crate::mz_offset::SHIFT_HINT);
            }
        }
        let a = crate::background_flag::answer(a, j.bg.as_ref(), &id, &mut s.note)?;
        answers.push((mz, a));
    }
    let text = assemble(j, &s, answers, split.as_ref())?;
    Ok((text, s.note.clone()))
}

pub fn xic(args: Vec<String>) -> Outcome {
    let j = match job(args) {
        Ok(Ok(j)) => j,
        Ok(Err(h)) => return Outcome::ok(format!("{h}\n").into_bytes()),
        Err(e) => return Outcome::fail(&e),
    };
    if j.dry {
        // the plan is what the run would do: the file must exist (exit 4), nothing is read from it
        if let Err(e) = std::fs::metadata(&j.file) {
            return Outcome::fail_error(
                &Error::new("err.flow.io").with("detail", format!("{}: {e}", j.file.display())),
            );
        }
        // an `auto` offset is the one thing the plan reads data for: its evidence is part of what the run would do
        let planned = match j.off {
            Spec::Auto { .. } => extract::with_tmp("xic", |tmp| {
                let mut s = extract::open_sample(&j.file, j.sample, tmp)?;
                let off = j.off.resolve(&mut s.routes.idx, j.pol)?;
                let note = crate::mz_offset::lines(&s.name, &off);
                Ok((off, note))
            }),
            Spec::Fixed(da) => Ok((Offset { da, auto: None }, String::new())),
            Spec::Zero => Ok((Offset::default(), String::new())),
        };
        return trace_cmd::finish(
            planned.map(|(off, note)| (plan(&j, &off), j.default_note() + &note)),
            &j.out,
        );
    }
    let mut o = trace_cmd::finish(extract::with_tmp("xic", |tmp| run(&j, tmp)), &j.out);
    // the refusal of the matrix is a data limit (1) and has a way out; a memory refusal of the index build keeps the code of its key
    let swept = o.error.as_ref().is_some_and(|f| {
        f.key == "error.memoryBudget"
            && f.params.iter().any(|(k, v)| k == "fase" && v == "xicSweep")
    });
    if swept {
        o.code = crate::exit::DATA;
        return o.with_hint(
            "sweep a narrower LO:HI or a larger STEP, or split the sweep in several calls",
        );
    }
    o
}

#[cfg(test)]
#[path = "trace_xic_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "trace_xic_sweep_tests.rs"]
mod sweep_tests;
