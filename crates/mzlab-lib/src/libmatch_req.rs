//! The request of a library match as JSON text, and its answer (`libmatch/1`): the one function the site's worker, the app and `mzlab-cli spectrum match` call,
//! so the three give the same bytes. The libraries are already open (`LibSet`); the request holds the query spectrum and the tolerances.
//!
//! Request: `{"prec": 301.1, "pol": 1, "mz": [...], "it": [...], "tol": 10, "tol_unit": "ppm"|"da", "frag_da": 0.01, "frag_ppm": 0, "top": 15,
//! "analogs": false, "min_shared": 1, "mask": 3, "names": ["a", "b"], "rt": 5.2, "chrom": "C18 / water-MeOH / 18 min"}`. `rt` (minutes) and `chrom` give a retention hint (`drt`) only for the libraries that state the same chromatography. Only `prec`, `mz` and `it` are required; with `"ei": true` (electron ionisation) `prec` is not read and `ri`, `ri_window` can be given (`matchres/ei.rs`); the defaults are listed in the schema notes of `libraries.md`.

use crate::error::{Error, Result};
use crate::frag_tol::FragTol;
use crate::io::Source;
use crate::libset::LibSet;
use crate::matchres::{match_ei, match_query, EiParams, MatchParams, MatchResult};
use crate::search::{Query, Tol};
use mzlab_picchi::sortc::SortC;
use serde_json::Value;

fn bad(field: &'static str) -> Error {
    Error::new("err.lib.match.request").with("field", field)
}

fn nums(v: &Value, field: &'static str) -> Result<Vec<f64>> {
    v.get(field)
        .and_then(Value::as_array)
        .ok_or_else(|| bad(field))?
        .iter()
        .map(|x| {
            x.as_f64()
                .filter(|n| n.is_finite())
                .ok_or_else(|| bad(field))
        })
        .collect()
}

fn num(v: &Value, field: &'static str, default: f64) -> Result<f64> {
    match v.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(x) => x
            .as_f64()
            .filter(|n| n.is_finite())
            .ok_or_else(|| bad(field)),
    }
}

/// The EI search settings of a request (`top`, `ri`, `ri_window`, `names`).
fn ei_params(v: &Value, frag: FragTol, mask: u16, pol: i8) -> Result<EiParams> {
    Ok(EiParams {
        frag,
        mask,
        top_compounds: num(v, "top", 15.0)?.clamp(1.0, 100.0) as usize,
        ri: match v.get("ri") {
            None | Some(Value::Null) => None,
            Some(_) => Some(num(v, "ri", 0.0)?),
        },
        ri_window: num(v, "ri_window", 0.0)?.max(0.0),
        pol,
        lib_names: lib_names(v),
    })
}

/// The `names` of a request: the library names the result echoes back.
fn lib_names(v: &Value) -> Vec<String> {
    v.get("names")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .map(|n| n.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Runs the request over the libraries of `set` and returns the `libmatch/1` document; a query with no usable peak gives an empty one.
pub fn match_text<S: Source>(set: &LibSet<S>, request: &str) -> Result<String> {
    let v: Value = serde_json::from_str(request).map_err(|_| bad("request"))?;
    let ei = v.get("ei").and_then(Value::as_bool).unwrap_or(false);
    // electron ionisation has no precursor: the entries with none are searched by fragments and retention index
    let prec = if ei { 0.0 } else { num(&v, "prec", f64::NAN)? };
    if !ei && (prec.is_nan() || prec <= 0.0) {
        return Err(bad("prec"));
    }
    let (mz, it) = (nums(&v, "mz")?, nums(&v, "it")?);
    if mz.len() != it.len() {
        return Err(bad("it"));
    }
    let pol = match num(&v, "pol", 0.0)? {
        p if p > 0.0 => 1,
        p if p < 0.0 => -1,
        _ => 0,
    };
    let tol = num(&v, "tol", 10.0)?;
    let exact = match v.get("tol_unit").and_then(Value::as_str).unwrap_or("ppm") {
        "ppm" => Tol::Ppm(tol),
        "da" => Tol::Da(tol),
        _ => return Err(bad("tol_unit")),
    };
    let frag = FragTol::from_params(
        num(&v, "frag_da", if ei { 0.3 } else { 0.01 })?,
        num(&v, "frag_ppm", 0.0)?,
    );
    let mask = match v.get("mask") {
        None | Some(Value::Null) => set.all(),
        Some(m) => {
            m.as_u64()
                .and_then(|m| u16::try_from(m).ok())
                .ok_or_else(|| bad("mask"))?
                & set.all()
        }
    };
    if ei {
        let p = ei_params(&v, frag, mask, pol)?;
        let Some(q) = Query::new(0.0, pol, &mz, &it) else {
            let mut m = MatchParams::new(exact, frag, mask);
            m.top_compounds = p.top_compounds;
            return Ok(MatchResult::empty(&m).to_json());
        };
        return Ok(match_ei(set, &q, &p)?.to_json());
    }
    let mut p = MatchParams::new(exact, frag, mask);
    p.pol = pol;
    p.top_compounds = num(&v, "top", 15.0)?.clamp(1.0, 100.0) as usize;
    p.rt = match v.get("rt") {
        None | Some(Value::Null) => None,
        Some(_) => Some(num(&v, "rt", 0.0)?),
    };
    p.chrom = v.get("chrom").and_then(Value::as_str).unwrap_or("").into();
    // 0 or 1: a higher value would cut the shortlist after it is ranked, not choose the best spectra that qualify
    p.min_shared = num(&v, "min_shared", 1.0)?.clamp(0.0, 1.0) as usize;
    p.analogs = v.get("analogs").and_then(Value::as_bool).unwrap_or(false);
    p.lib_names = lib_names(&v);
    let Some(q) = Query::new(prec, pol, &mz, &it) else {
        return Ok(crate::matchres::MatchResult::empty(&p).to_json());
    };
    Ok(match_query(set, &q, &p)?.to_json())
}

/// The `.mzlib` files of a list of paths: a file is itself, a folder gives the `.mzlib` files in it by name. At most 16 (`libset::MAX_LIBS`) are kept by the set itself.
#[cfg(not(target_arch = "wasm32"))]
pub fn library_files(paths: &[std::path::PathBuf]) -> Result<Vec<std::path::PathBuf>> {
    let mut out = Vec::new();
    for p in paths {
        if p.is_dir() {
            let io = || Error::new("lib.err.io").with("path", p.display());
            let mut inner = Vec::new();
            for e in std::fs::read_dir(p).map_err(|_| io())? {
                inner.push(e.map_err(|_| io())?.path());
            }
            inner.retain(|f| {
                f.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("mzlib"))
            });
            inner.sortc_by(|a, b| a.cmp(b));
            out.extend(inner);
        } else {
            out.push(p.clone());
        }
    }
    Ok(out)
}

/// Opens the `.mzlib` files of `paths` (see `library_files`) and runs the request over them: what `mzlab-cli spectrum match` and the app's `libmatch` op call.
/// Without `names` in the request the libraries are named by their file stem.
#[cfg(not(target_arch = "wasm32"))]
pub fn match_files(paths: &[std::path::PathBuf], request: &str) -> Result<String> {
    use crate::io::ReadSeekSource;
    use crate::read::{Library, CACHE_BYTES};
    let files = library_files(paths)?;
    if files.is_empty() {
        return Err(bad("lib"));
    }
    let mut libs = Vec::with_capacity(files.len());
    // a slim file (no Flash index: a package as downloaded, copied by hand) is completed in a copy of its own, removed when the search is done
    let mut copies: Vec<std::path::PathBuf> = Vec::new();
    for (n, f) in files.iter().enumerate() {
        let open = |p: &std::path::Path| -> Result<Library<ReadSeekSource<std::fs::File>>> {
            let file = std::fs::File::open(p)
                .map_err(|_| Error::new("lib.err.io").with("path", f.display()))?;
            Library::open(ReadSeekSource::new(file)?, CACHE_BYTES / files.len())
        };
        let lib = open(f)?;
        if lib.is_indexed() {
            libs.push(lib);
            continue;
        }
        drop(lib);
        static COPIES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = COPIES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let copy = std::env::temp_dir().join(format!(
            "mzlab-slim-{}-{serial}-{n}.mzlib",
            std::process::id()
        ));
        let done = (|| -> Result<()> {
            std::fs::copy(f, &copy)
                .map_err(|_| Error::new("lib.err.io").with("path", f.display()))?;
            let io = crate::io::FileIo::new(
                std::fs::File::options()
                    .read(true)
                    .write(true)
                    .open(&copy)
                    .map_err(|_| Error::new("lib.err.io"))?,
            );
            let scratch = std::fs::File::options()
                .read(true)
                .write(true)
                .create(true)
                .truncate(true)
                .open(copy.with_extension("scratch"))
                .map_err(|_| Error::new("lib.err.io"))?;
            let slim = Library::open(io.clone(), CACHE_BYTES / 4)?;
            let r = crate::build::complete_index(
                &slim,
                &mut io.clone(),
                crate::io::FileIo::new(scratch),
            );
            let _ = std::fs::remove_file(copy.with_extension("scratch"));
            r.map(|_| ())
        })();
        copies.push(copy.clone());
        done?;
        libs.push(open(&copy)?);
    }
    let result = match_set(libs, &files, request);
    for c in &copies {
        let _ = std::fs::remove_file(c);
    }
    result
}

#[cfg(not(target_arch = "wasm32"))]
fn match_set<S: crate::io::Source>(
    libs: Vec<crate::read::Library<S>>,
    files: &[std::path::PathBuf],
    request: &str,
) -> Result<String> {
    let set = LibSet::new(libs)?;
    let mut v: Value = serde_json::from_str(request).map_err(|_| bad("request"))?;
    if let Some(o) = v.as_object_mut().filter(|o| !o.contains_key("names")) {
        let names: Vec<Value> = files
            .iter()
            .map(|f| {
                Value::from(
                    f.file_stem()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                )
            })
            .collect();
        o.insert("names".into(), names.into());
    }
    match_text(&set, &v.to_string())
}
