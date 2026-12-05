//! Text of the spectrum files (MGF, MSP, MassBank, SIRIUS `.ms`): the number formats and the SIRIUS compound and feature blocks that every writer shares.
//! `fixed` is the JavaScript `toFixed` the pages used to call (the exact decimal expansion, a tie rounds away from zero), so the files keep their digits.

use std::fmt::Write;

/// `v` with `d` decimals the way `Number.prototype.toFixed` writes it: the nearest value of the exact expansion, a tie away from zero. Not finite: `""`.
pub fn fixed(v: f64, d: usize) -> String {
    if !v.is_finite() {
        return String::new();
    }
    // 60 more digits hold the whole expansion of any double of these sizes, so the digit after the last kept one is the real one
    let wide = format!("{:.*}", d + 60, v.abs());
    let (int, frac) = wide.split_once('.').unwrap_or((&wide, ""));
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().take(d)).collect();
    if frac.as_bytes().get(d).is_some_and(|c| *c >= b'5') {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            if digits[i] == b'9' {
                digits[i] = b'0';
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let cut = digits.len() - d;
    let mut s = String::new();
    if v < 0.0 {
        s.push('-');
    }
    s.push_str(&String::from_utf8_lossy(&digits[..cut]));
    if d > 0 {
        s.push('.');
        s.push_str(&String::from_utf8_lossy(&digits[cut..]));
    }
    s
}

/// `fixed` without the trailing zeros (and without a bare point): the numbers of a `.ms` file.
pub fn trimmed(v: f64, d: usize) -> String {
    let mut s = fixed(v, d);
    if s.contains('.') {
        let keep = s.trim_end_matches('0').trim_end_matches('.').len();
        s.truncate(keep);
    }
    s
}

/// The first line of a SIRIUS `.ms` file.
pub const SIRIUS_HEADER: &str =
    "# mzLab export for SIRIUS 6 (.ms). Spectra only; nothing here is an identification.";

/// One MS2 spectrum of a compound: its collision energy (text as the caller writes it) and its peaks.
pub struct Ms2Block<'a> {
    pub collision: Option<&'a str>,
    pub peaks: &'a [(f64, f64)],
}

/// One compound of a `.ms` file; `rt_min` is in minutes (written in seconds).
pub struct SiriusCompound<'a> {
    pub name: &'a str,
    pub mass: f64,
    pub ion: &'a str,
    pub formula: Option<&'a str>,
    pub rt_min: Option<f64>,
    pub ms1: &'a [(f64, f64)],
    pub ms2: &'a [Ms2Block<'a>],
}

fn peaks(o: &mut String, p: &[(f64, f64)]) {
    for (m, y) in p {
        let _ = writeln!(o, "{} {}", trimmed(*m, 5), trimmed(*y, 1));
    }
}

/// The block of one compound, led by an empty line: name, parent mass, ionisation, formula and time when known, the MS1 and each MS2.
pub fn sirius_compound(o: &mut String, c: &SiriusCompound) {
    let _ = writeln!(o, "\n>compound {}", c.name);
    let _ = writeln!(o, ">parentmass {}", trimmed(c.mass, 5));
    let _ = writeln!(o, ">ionization {}", c.ion);
    if let Some(f) = c.formula {
        let _ = writeln!(o, ">formula {f}");
    }
    if let Some(rt) = c.rt_min {
        let _ = writeln!(o, ">rt {}s", trimmed(rt * 60.0, 1));
    }
    if !c.ms1.is_empty() {
        o.push_str(">ms1\n");
        peaks(o, c.ms1);
    }
    for s in c.ms2 {
        match s.collision {
            Some(e) => {
                let _ = writeln!(o, ">collision {e}");
            }
            None => o.push_str(">ms2\n"),
        }
        peaks(o, s.peaks);
    }
}

/// `v` with `d` decimals as Rust writes it (`{:.d$}`), without the trailing zeros: the numbers of the feature-table `.ms`, whose bytes the Flow exports keep.
pub fn rounded(v: f64, d: usize) -> String {
    let mut s = format!("{v:.d$}");
    if s.contains('.') {
        let keep = s.trim_end_matches('0').trim_end_matches('.').len();
        s.truncate(keep);
    }
    s
}

/// One feature of a feature table in a `.ms` file: named after the row, the ionisation of the polarity, no formula (SIRIUS finds it).
pub struct SiriusFeature<'a> {
    pub name: &'a str,
    pub mass: f64,
    pub ion: &'a str,
    pub rt_min: Option<f64>,
    pub ms1: &'a [(f64, f64)],
    pub ms2: &'a [(f64, f64)],
}

fn rounded_peaks(o: &mut String, p: &[(f64, f64)]) {
    for (m, y) in p {
        let _ = writeln!(o, "{} {}", rounded(*m, 5), rounded(*y, 1));
    }
}

/// The block of one feature, led by an empty line: the one writer of the Flow feature-table export and of the mzFinder table export.
pub fn sirius_feature(o: &mut String, f: &SiriusFeature) {
    let _ = writeln!(o, "\n>compound {}", f.name);
    let _ = writeln!(o, ">parentmass {}", rounded(f.mass, 5));
    let _ = writeln!(o, ">ionization {}", f.ion);
    if let Some(rt) = f.rt_min {
        let _ = writeln!(o, ">rt {}s", rounded(rt * 60.0, 1));
    }
    if !f.ms1.is_empty() {
        o.push_str(">ms1\n");
        rounded_peaks(o, f.ms1);
    }
    o.push_str(">ms2\n");
    rounded_peaks(o, f.ms2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_rounds_like_to_fixed() {
        assert_eq!(fixed(2.5, 0), "3");
        assert_eq!(fixed(0.125, 2), "0.13");
        assert_eq!(fixed(12.25, 1), "12.3");
        assert_eq!(fixed(-0.125, 2), "-0.13");
        assert_eq!(fixed(285.1234, 5), "285.12340");
        assert_eq!(fixed(9.999996, 5), "10.00000");
        assert_eq!(fixed(1.005, 2), "1.00");
        assert_eq!(fixed(0.0, 4), "0.0000");
        assert_eq!(fixed(f64::NAN, 2), "");
    }

    #[test]
    fn trimmed_drops_the_zeros() {
        assert_eq!(trimmed(138.0662, 5), "138.0662");
        assert_eq!(trimmed(100000.0, 1), "100000");
        assert_eq!(trimmed(0.0, 1), "0");
    }

    #[test]
    fn a_compound_block() {
        let ms2 = [Ms2Block {
            collision: Some("35"),
            peaks: &[(110.0713, 12000.0)],
        }];
        let mut o = String::new();
        sirius_compound(
            &mut o,
            &SiriusCompound {
                name: "a",
                mass: 195.0877,
                ion: "[M+H]+",
                formula: None,
                rt_min: Some(5.2),
                ms1: &[],
                ms2: &ms2,
            },
        );
        assert_eq!(o, "\n>compound a\n>parentmass 195.0877\n>ionization [M+H]+\n>rt 312s\n>collision 35\n110.0713 12000\n");
    }

    #[test]
    fn a_feature_block() {
        let mut o = String::new();
        sirius_feature(
            &mut o,
            &SiriusFeature {
                name: "feature_7",
                mass: 184.13320,
                ion: "[M-H]-",
                rt_min: Some(5.2),
                ms1: &[(184.1332, 1000.0)],
                ms2: &[(110.07130, 12000.04)],
            },
        );
        assert_eq!(o, "\n>compound feature_7\n>parentmass 184.1332\n>ionization [M-H]-\n>rt 312s\n>ms1\n184.1332 1000\n>ms2\n110.0713 12000\n");
        assert_eq!(rounded(12.0, 1), "12");
    }
}
