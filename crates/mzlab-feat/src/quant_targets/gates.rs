//! The checks that decide `detected` or `forced` for one peak of `quant.targets`, each with the number it measured and the limit it met or missed,
//! so the log can show the evidence of every rejection (value, threshold, shape numbers). The same list sets the row flags. A shape gate that is
//! off is still listed with its measured value and no limit, so a user can read what limit would have separated the peaks.

use super::params::Params;
use super::run::{Hit, Row};
use super::targets::Target;

pub(crate) use mzlab_core::shape_gates::Check;

/// The flag a failed check sets: the S/N one is `below_threshold`, every shape one `bad_shape`.
pub(crate) fn flag_of(name: &str) -> &'static str {
    if name == "sn" {
        "below_threshold"
    } else {
        "bad_shape"
    }
}

/// The checks of `h` under `p`, in a fixed order: S/N, points and shape (always judged), then the three shape gates (the one implementation of
/// `mzlab_core::shape_gates`, judged only when set).
pub(crate) fn checks(h: &Hit, p: &Params) -> Vec<Check> {
    let min = |name, v: f64, limit: f64| Check {
        name,
        value: Some(v),
        limit: Some(limit),
        min: true,
        pass: v >= limit,
    };
    let mut v = vec![
        min("sn", h.sn, p.min_sn),
        min("points", h.points as f64, p.min_points as f64),
        min("shape", h.shape, p.min_shape),
    ];
    v.extend(p.gates().checks(h));
    v
}

/// The detected row with the smallest `key` of its peak: (target id, value). The first one wins a tie, so the log is stable.
pub(crate) fn weakest(
    rows: &[Row],
    targets: &[Target],
    key: impl Fn(&Hit) -> f64,
) -> Option<(String, f64)> {
    rows.iter()
        .filter(|r| r.detected())
        .filter_map(|r| r.hit.as_ref().map(|h| (r.target, key(h))))
        .fold(None, |best: Option<(usize, f64)>, (t, v)| match best {
            Some((_, b)) if b <= v => best,
            _ => Some((t, v)),
        })
        .map(|(t, v)| (targets[t].id.clone(), v))
}
