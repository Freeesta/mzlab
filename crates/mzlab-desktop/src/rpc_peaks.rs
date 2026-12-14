//! `rpc` op `peaks`: the peak measures of `qualita.js` (`window.QUALITA`) in the app, which carries no engine `.wasm` (APP-ENGINE-WASM-GAP). The page
//! sends the name of the `.wasm` export `peaks-worker.js` would call and its arguments in order (`peaks-kernel.js`); this calls the same body in
//! `mzlab_core::peakq::page_kernels` / `page_kernels_text`. A number that JSON cannot hold travels as text ("NaN", "Infinity", "-Infinity", "-0"), so every
//! argument arrives with its bits. Answer: the text of a text kernel, else little-endian `f64`: the return value, then the `out` buffer.

use mzlab_core::error::{Error, Result};
use mzlab_core::peakq::page_kernels as k;
use mzlab_core::peakq::page_kernels_text as t;
use serde_json::Value;

use crate::rpc::{text, Answer};

/// One argument as a number: a JSON number, or the text of one JSON cannot hold; anything else is NaN, as `Number(undefined)` is in the page.
fn num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) if s == "-0" => -0.0,
        Value::String(s) => s.parse().unwrap_or(f64::NAN),
        Value::Bool(b) => f64::from(u8::from(*b)),
        _ => f64::NAN,
    }
}

/// One argument as an array of numbers (a `Float64Array` of the page).
fn arr(v: &Value) -> Vec<f64> {
    v.as_array()
        .map(|a| a.iter().map(num).collect())
        .unwrap_or_default()
}

/// A count or index argument, as wasm-bindgen turns a JS number into `u32` (truncated, wrapped; NaN = 0).
fn u(v: &Value) -> u32 {
    let x = num(v);
    if x.is_finite() {
        (x.trunc() as i64) as u32
    } else {
        0
    }
}

/// The answer of a kernel that fills `out`: its return value, then `out`.
fn bytes(ret: f64, out: &[f64]) -> Result<Answer> {
    Ok(Answer::Bytes(
        std::iter::once(ret)
            .chain(out.iter().copied())
            .flat_map(f64::to_le_bytes)
            .collect(),
    ))
}

/// `p` = `{fn, a: [arguments], out: length of the out buffer}`.
pub(crate) fn run(p: &Value) -> Result<Answer> {
    let a = |i: usize| &p["a"][i];
    let (f, n) = (|i| arr(a(i)), |i| num(a(i)));
    let b = |i: usize| a(i).as_bool().unwrap_or(false);
    let mut out = vec![0.0; p["out"].as_u64().unwrap_or(0).min(1 << 26) as usize];
    let r = match p["fn"].as_str().unwrap_or("") {
        "detect_peaks" => k::detect_peaks(&f(0), &f(1), u(a(2)) as u8, &mut out),
        "auto_integrate" => {
            k::auto_integrate(&f(0), &f(1), n(2), n(3), u(a(4)), n(5), n(6), &mut out)
        }
        "lr_edges" => k::lr_edges(&f(0), &f(1), n(2), b(3), &f(4), &mut out),
        "peak_quality" => k::peak_quality(&f(0), &f(1), u(a(2)), u(a(3)), &mut out),
        "label_peaks" => k::label_peaks(&f(0), &f(1), u(a(2)), n(3), n(4), b(5), &mut out),
        "main_peak" => k::main_peak(&f(0), &f(1), b(2), &mut out),
        "flat_window" => k::flat_window(&f(0), n(1), u(a(2)), &mut out),
        "trace_fondo" => k::trace_fondo(&f(0), &f(1), &f(2), &mut out),
        "fondo_front" => return bytes(k::fondo_front(&f(0), &f(1)), &[]),
        "peak_area" => return text(t::peak_area(&f(0), &f(1), n(2), n(3), u(a(4)), &f(5))),
        "window_end" => {
            return text(t::window_end(
                &f(0),
                n(1),
                n(2),
                n(3),
                u(a(4)) as i32,
                n(5),
                n(6),
            ))
        }
        "lr_auto_integrate" => return text(t::lr_auto_integrate(&f(0), &f(1), n(2), n(3), &f(4))),
        "noise_floor" => return text(t::noise_floor(&f(0), &f(1), &f(2), &f(3))),
        "lr_click" => return text(t::lr_click(&f(0), &f(1), n(2), b(3), &f(4), &f(5))),
        "hr_click" => return text(t::hr_click(&f(0), &f(1), n(2), n(3), &f(4), &f(5))),
        other => return Err(Error::new("rpc.unknown").with("op", other)),
    };
    bytes(f64::from(r), &out)
}

/// `rpc` op `msncomplete`: the view of a saved fragmentation graph that has none (`infusione-grafo-apri.js`), the body of the `complete` export
/// of the `msngrafo` `.wasm`, which the app does not carry. `p` = `{json}`; a refusal is the same `{error_key, params}` the export throws.
pub(crate) fn msn_complete(p: &Value) -> Result<Answer> {
    text(mzlab_core::msngraph::completa(
        p["json"].as_str().unwrap_or(""),
    )?)
}

/// `zip` / `unzip` of «Export my data» and «Import my data» (`esporta-dati-worker.js`): the packed entries in, the stored ZIP out, or back
/// (`mzlab_core::zip`, the body of the engine's `zip` and `unzip` exports). The bytes travel as the body of the request and of the answer.
/// A failure is the text the engine's export throws.
pub(crate) fn zip(op: &str, body: &[u8]) -> std::result::Result<Vec<u8>, String> {
    if op == "unzip" {
        mzlab_core::zip::unzip_packed(body)
    } else {
        mzlab_core::zip::zip_packed(body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// An invented trace: two Gaussian peaks on a small baseline.
    fn trace() -> (Vec<f64>, Vec<f64>) {
        let rt: Vec<f64> = (0..200).map(|i| f64::from(i) * 0.01).collect();
        let g = |t: f64, c: f64, h: f64| h * (-(t - c).powi(2) / (2.0 * 0.03f64.powi(2))).exp();
        let y = rt
            .iter()
            .map(|&t| {
                50.0 + g(t, 0.6, 4000.0) + g(t, 1.3, 1500.0) + f64::from((t * 977.0) as u32 % 7)
            })
            .collect();
        (rt, y)
    }

    fn le(b: &[u8]) -> Vec<u64> {
        b.chunks(8)
            .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
            .collect()
    }

    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }

    fn ask(f: &str, a: Value, out: usize) -> Answer {
        run(&json!({ "fn": f, "a": a, "out": out })).unwrap()
    }

    #[test]
    fn every_out_kernel_answers_the_bits_of_the_core_body() {
        let (rt, y) = trace();
        let mut out = vec![0.0; 640];
        let r = k::detect_peaks(&rt, &y, 0, &mut out);
        let Answer::Bytes(b) = ask("detect_peaks", json!([rt, y, 0]), 640) else {
            panic!()
        };
        assert_eq!(
            le(&b),
            bits(&std::iter::once(f64::from(r)).chain(out).collect::<Vec<_>>())
        );
        assert!(r >= 2, "both invented peaks found");

        let mut out = vec![0.0; 3];
        let r = k::peak_quality(&rt, &y, 45, 75, &mut out);
        let Answer::Bytes(b) = ask("peak_quality", json!([rt, y, 45, 75]), 3) else {
            panic!()
        };
        assert_eq!(le(&b), bits(&[f64::from(r), out[0], out[1], out[2]]));

        // NaN and -0 travel as text and reach the kernel with their bits.
        let params = [3.0, f64::NAN, -0.0, 0.5, 10.0, 7.0, f64::NAN];
        let mut out = vec![0.0; 8 + y.len()];
        let r = k::trace_fondo(&rt, &y, &params, &mut out);
        let wire = json!([rt, y, [3.0, "NaN", "-0", 0.5, 10.0, 7.0, "NaN"]]);
        let Answer::Bytes(b) = ask("trace_fondo", wire, 8 + y.len()) else {
            panic!()
        };
        assert_eq!(
            le(&b),
            bits(&std::iter::once(f64::from(r)).chain(out).collect::<Vec<_>>())
        );

        let mut out = vec![0.0; 256];
        let r = k::label_peaks(&rt, &y, 64, 0.05, 3.0, false, &mut out);
        let Answer::Bytes(b) = ask("label_peaks", json!([rt, y, 64, 0.05, 3.0, false]), 256) else {
            panic!()
        };
        assert_eq!(
            le(&b),
            bits(&std::iter::once(f64::from(r)).chain(out).collect::<Vec<_>>())
        );
    }

    #[test]
    fn text_kernels_answer_the_core_text() {
        let (rt, y) = trace();
        let Answer::Text(s) = ask("peak_area", json!([rt, y, 0.5, 0.7, 1, []]), 0) else {
            panic!()
        };
        assert_eq!(s, t::peak_area(&rt, &y, 0.5, 0.7, 1, &[]));
        assert!(!s.is_empty());
        let ask_ = [f64::NAN, f64::NAN, 0.5, 0.7];
        let Answer::Text(s) = ask(
            "noise_floor",
            json!([rt, y, ["NaN", "NaN", 0.5, 0.7], ["NaN"]]),
            0,
        ) else {
            panic!()
        };
        assert_eq!(s, t::noise_floor(&rt, &y, &ask_, &[f64::NAN]));
        assert!(run(&json!({ "fn": "nope", "a": [] })).is_err());
    }

    #[test]
    fn zip_and_unzip_are_the_core_writer_and_reader() {
        let name = b"a/b.txt";
        let data = b"invented bytes";
        let mut packed = Vec::new();
        packed.extend((name.len() as u16).to_le_bytes());
        packed.extend((data.len() as u32).to_le_bytes());
        packed.extend(name);
        packed.extend(data);
        let z = zip("zip", &packed).unwrap();
        assert_eq!(z, mzlab_core::zip::zip_packed(&packed).unwrap());
        assert_eq!(zip("unzip", &z).unwrap(), packed);
        assert!(zip("unzip", b"not a zip").is_err());
    }

    #[test]
    fn msn_complete_is_the_core_completion() {
        let small = r#"{"schema":"msn-graph/1","nodes":[],"edges":[]}"#;
        for g in [small, "{", ""] {
            let ours = match msn_complete(&json!({ "json": g })) {
                Ok(Answer::Text(t)) => Ok(t),
                Ok(Answer::Bytes(_)) => panic!("text expected"),
                Err(e) => Err(e.to_json()),
            };
            assert_eq!(
                ours,
                mzlab_core::msngraph::completa(g).map_err(|e| e.to_json())
            );
        }
    }
}
