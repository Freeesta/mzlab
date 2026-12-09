//! The comparison of `isofit` as a CSV table (`"format":"csv"` of the request): one row per theoretical stick, then the observed peaks no stick
//! explains, then the facts of the comparison (formula, adduct, scale, score, the spectrum as the caller names it) and the citation line.
//! Numbers are the ones of `iso-fit/1`, with the same rounding; the decimal point is always a point.

use crate::isofit::Fit;
use crate::isofit_json::{how_text, terms, Request};
use crate::json::{round, Out};

/// A CSV field: quoted when it holds a comma, a quote or a line break.
fn field(t: &mut Out, lead: &str, s: &str) {
    let quote = s.bytes().any(|b| matches!(b, b',' | b'"' | b'\n' | b'\r'));
    t.raw(lead).raw(if quote { "\"" } else { "" });
    for c in s.chars() {
        if c == '"' {
            t.0.push('"');
        }
        t.0.push(c);
    }
    t.raw(if quote { "\"" } else { "" });
}

/// `lead`, then a number as `iso-fit/1` writes it (same rounding, same text), nothing when there is none. Out of line: one copy in the `.wasm`.
#[inline(never)]
fn cell(t: &mut Out, lead: &str, v: Option<f64>, dec: usize) {
    t.raw(lead);
    if let Some(x) = v {
        t.num(round(x, dec));
    }
}

/// The table text, lines ended by `\n`.
pub fn csv(r: &Request, f: &Fit) -> String {
    let rel = |y: f64| if f.factor > 0.0 { y / f.factor } else { 0.0 };
    let mut t = Out(String::from(
        "stick,mz_theoretical,mz_observed,delta_mz_da,delta_mz_ppm,rel_theoretical_pct,rel_observed_pct,delta_rel_points,found\n",
    ));
    for s in &f.sticks {
        t.raw("M");
        if s.off != 0 {
            t.raw("+").int(i64::from(s.off));
        }
        let ob = s.obs.map(|x| (x.mz, rel(x.y)));
        for (v, dec) in [
            (Some(s.mz), 5),
            (ob.map(|x| x.0), 5),
            (ob.map(|x| x.0 - s.mz), 5),
            (ob.map(|x| (x.0 - s.mz) / s.mz * 1e6), 2),
            (Some(s.rel), 3),
            (ob.map(|x| x.1), 3),
            (ob.map(|x| x.1 - s.rel), 3),
        ] {
            cell(&mut t, ",", v, dec);
        }
        t.raw(if ob.is_some() { ",yes\n" } else { ",no\n" });
    }
    for u in &f.unexplained {
        cell(&mut t, "unexplained,,", Some(u.mz), 5);
        cell(&mut t, ",,,,", Some(rel(u.y)), 3);
        t.raw(",,\n");
    }
    let (found, mass, intensity) = terms(f);
    field(&mut t, "\nformula,", &r.formula);
    field(&mut t, "\nadduct,", &r.adduct);
    t.raw(if r.params.hr {
        "\nmode,hr\nscale,"
    } else {
        "\nmode,unit\nscale,"
    })
    .raw(how_text(f));
    cell(&mut t, "\nscale_factor,", Some(f.factor), 12);
    cell(&mut t, "\nscore,", Some(f.score), 4);
    cell(&mut t, "\nscore_mass,", mass, 4);
    cell(&mut t, "\nscore_intensity,", intensity, 4);
    t.raw("\nsticks_found,").int(found as i64);
    t.raw(" of ").int(f.sticks.len() as i64);
    t.raw("\nunexplained,").int(f.unexplained.len() as i64);
    field(&mut t, "\nspectrum,", &r.label);
    field(&mut t, "\n", &crate::cite::text());
    t.raw("\n");
    t.0
}
