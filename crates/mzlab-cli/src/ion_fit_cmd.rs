//! `mzlab-cli ion fit SPEC.json|- [--set NAME=VALUE,...]`: the isotope pattern of a formula against one measured spectrum, stick by stick
//! (`iso-fit/1`, `mzlab_core::isofit::fit_text`), byte for byte what the page (the library `.wasm`) and the app (`isofit` op) answer. The command
//! only builds the request: the points of the spectrum file, the request members that file carries, and the ones given with `--set`.

use mzlab_core::isofit_json::PARAMS;
use mzlab_core::json::{parse, Out, Value};

use crate::Outcome;

pub const HELP: &str = "mzlab-cli ion fit: the isotope pattern of a formula against a measured spectrum, stick by stick, as JSON (iso-fit/1).

usage: mzlab-cli ion fit SPEC.json|- [--set NAME=VALUE,...]

  SPEC.json   the points of ONE spectrum: the answer of `mzlab-cli spectrum get FILE --rt A,B` (spectrum/1, \"points\": [[mz, y], ...])
              or {\"mz\": [...], \"y\": [...]}; - reads the standard input. The file may carry the members below too (a whole request);
              --set wins over the file
  --set       comma separated or repeated:
              formula=C10H12Cl2N2O (the neutral formula) and adduct=[M+H]+ (a name of the catalogue): both needed, here or in the file
              mode=unit (default): the sticks of `ion pattern`, one per nominal mass, tolerance in Da (triple quadrupole);
              mode=hr: the fine structure merged at the width of the instrument, tolerance in ppm
              kind=auto (default) reads from the spacing of the points whether they are a profile or centroids and says so (\"kind\");
              kind=profile, kind=centroid: the caller's word
              scale=fit (default): the observed intensities are scaled by least squares over the sticks found; scale=mono: on M alone
              min_rel=1 (lowest stick compared and lowest unexplained peak listed, % of the highest stick)
              unit: tol_da=0.5 (divided by the charge), margin=1.5 (Da each side of the sticks, the window to zoom on), sigma_da=0.2
              hr:   tol_ppm=5, margin=0.5, sigma_ppm=3, and ONE width: r200=0 (resolving power at m/z 200; 0 = the whole fine structure),
                    width_da or width_ppm (full width at half height)
              sigma_int=0.1 (expected relative intensity error of the score)

  mzlab-cli spectrum get run.mzML --rt 6.2,6.4 | mzlab-cli ion fit - --set 'formula=C10H12Cl2N2O,adduct=[M+H]+'

The answer: \"sticks\": per theoretical stick {off, mz_theo, rel_theo, found, mz_obs, int_obs, rel_obs, d_mz_da, d_mz_ppm, d_rel (points),
d_rel_pct}; \"unexplained\": observed peaks of the cluster no stick takes; \"scale\" {factor, how}; \"window\" {mz0, mz1, y_top}; \"score\" {value 0-1,
mass, intensity, found, sticks, unexplained}; \"params\": every parameter with its value and source (given or default); \"warnings\".
The pattern is never moved onto the peaks: a shifted mass scale shows as d_mz_da. Evidence, not a verdict; the warnings also go to stderr.
Exit 1 an ion that cannot be (the adduct removes more atoms than there are, an element without isotope data); 2 a bad formula, adduct name
or parameter; 4 an unreadable spectrum. A spectrum with no peak of the pattern is an answer (exit 0) with its warnings.";

/// The text members of a request (`format=csv` prints the table instead of `iso-fit/1`, `label` names the spectrum in it).
const TEXTS: [&str; 7] = [
    "formula", "adduct", "mode", "kind", "scale", "format", "label",
];

/// `"mz":[..],"y":[..]` of a spectrum document (`points`, or `mz` and `y`), or `None` when it holds neither.
fn points(doc: &Value) -> Option<String> {
    let nums = |k: &str| -> Option<Vec<f64>> { doc.get(k)?.arr().iter().map(Value::f64).collect() };
    let (mz, y): (Vec<f64>, Vec<f64>) = match doc.get("points") {
        Some(p) => {
            let pair = |x: &Value| {
                x.at(0)
                    .and_then(Value::f64)
                    .zip(x.at(1).and_then(Value::f64))
            };
            p.arr()
                .iter()
                .map(pair)
                .collect::<Option<Vec<_>>>()?
                .into_iter()
                .unzip()
        }
        None => (nums("mz")?, nums("y")?),
    };
    let mut o = Out::default();
    o.raw("\"mz\":").floats(&mz).raw(",\"y\":").floats(&y);
    (mz.len() == y.len()).then_some(o.0)
}

/// The stderr lines: what was found, and each warning as the catalogue says it.
fn notes(doc: &str) -> String {
    let Ok(v) = parse(doc.as_bytes()) else {
        return String::new();
    };
    let at = |a: &str, b: &str| v.get(a).and_then(|x| x.get(b));
    let num = |a: &str, b: &str| at(a, b).and_then(Value::f64).unwrap_or(0.0);
    let mut s = format!(
        "note: {} of {} sticks found, {} unexplained, score {} (scale: {}, {} points)\n",
        num("score", "found"),
        num("score", "sticks"),
        num("score", "unexplained"),
        num("score", "value"),
        at("scale", "how").and_then(Value::str).unwrap_or(""),
        at("kind", "value").and_then(Value::str).unwrap_or("")
    );
    for w in v.get("warnings").map_or(&[][..], Value::arr) {
        let key = w.get("key").and_then(Value::str).unwrap_or("");
        let text = |x: &Value| x.f64().map_or(String::new(), |n| n.to_string());
        let par = w.entries().iter().filter(|(k, _)| k != "key");
        let par = par.map(|(k, x)| (k.clone(), text(x))).collect();
        s += &format!("warning: {}\n", crate::error_text::notice_text(key, par));
    }
    s
}

pub fn run(args: Vec<String>) -> Outcome {
    let mut pos = Vec::new();
    // the request members given with --set: name and JSON value
    let mut set: Vec<(String, String)> = Vec::new();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--help" | "-h" => return Outcome::ok(format!("{HELP}\n").into_bytes()),
            "--set" => {
                let Some(v) = it.next() else {
                    return Outcome::fail("--set needs NAME=VALUE");
                };
                for item in v.split(',').filter(|i| !i.is_empty()) {
                    let mut o = Out::default();
                    match item.split_once('=') {
                        Some((k, x)) if TEXTS.contains(&k) => {
                            o.str(x);
                            set.push((k.to_string(), o.0));
                        }
                        Some((k, x)) if PARAMS.contains(&k) && x.parse::<f64>().is_ok() => {
                            o.num(x.parse().unwrap_or(0.0));
                            set.push((k.to_string(), o.0));
                        }
                        _ => {
                            let names = [&TEXTS[..], &PARAMS[..]].concat().join(", ");
                            let e = mzlab_core::Error::new("err.iso.fit.set")
                                .with("item", item)
                                .with("names", names);
                            return Outcome::fail_error(&e);
                        }
                    }
                }
            }
            o if o.starts_with("--") => return Outcome::fail(&format!("unknown option {o}")),
            _ => pos.push(a),
        }
    }
    let [src] = pos.as_slice() else {
        return Outcome::fail("ion fit needs one spectrum file (or - for the standard input)");
    };
    let text = match crate::emit::text_in(src) {
        Ok(t) => t,
        Err(e) => return Outcome::fail(&e),
    };
    let doc = parse(text.as_bytes()).ok();
    let Some(pts) = doc.as_ref().and_then(points) else {
        let e = mzlab_core::Error::new("err.iso.fit.input").with("what", "spectrum");
        return Outcome::fail_error(&e);
    };
    // the request members the file carries, unless --set gives them
    let from_file = doc.iter().flat_map(|d| d.entries()).filter(|(k, _)| {
        (TEXTS.contains(&k.as_str()) || PARAMS.contains(&k.as_str()))
            && !set.iter().any(|(n, _)| n == k)
    });
    let mut req = Out::default();
    req.raw("{").raw(&pts);
    for (k, v) in from_file {
        req.raw(",").str(k).raw(":");
        mzlab_core::json::write_value(&mut req, v);
    }
    for (k, v) in &set {
        req.raw(",").str(k).raw(":").raw(v);
    }
    req.raw("}");
    match mzlab_core::isofit::fit_text(&req.0) {
        // the CSV table ends its own lines and carries no warnings to repeat
        Ok(t) if !t.starts_with('{') => Outcome::ok(t.into_bytes()),
        Ok(j) => {
            let mut o = Outcome::ok(format!("{j}\n").into_bytes());
            o.stderr += &notes(&j);
            o
        }
        Err(e) => Outcome::fail_error(&e),
    }
}

#[cfg(test)]
#[path = "ion_fit_cmd_tests.rs"]
pub(crate) mod tests;
