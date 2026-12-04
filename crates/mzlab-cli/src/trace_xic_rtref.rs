//! `trace xic --rt-ref MZ@RT[:SPAN]`: the opt-in internal RT reference. The engine (`mzlab_core::rtref`) measures the shift of the file on the
//! reference ion and writes every trace in the reference frame, the bytes of `/api/xic?..&rtref=`; this reads the flag and says what was done.

use mzlab_core::error::Result;
use mzlab_core::rtref::{shift_trace, Shift, Spec};

use crate::extract::{self, Parsed, Sample};
use crate::trace_cmd::Answer;

/// The flag (`None` when absent); a bad spec is a usage error (exit 2) worded by its key.
pub(super) fn flag(p: &Parsed) -> std::result::Result<Option<Spec>, String> {
    let Some(t) = p.get("--rt-ref") else {
        return Ok(None);
    };
    Spec::parse(t).map(Some).map_err(|e| {
        e.params
            .iter()
            .fold(e.key.to_string(), |a, (k, v)| format!("{a} {k}={v}"))
    })
}

/// The member of the dry-run plan: the reference as it will be measured (the plan reads no data).
pub(super) fn plan_member(spec: Option<Spec>) -> String {
    spec.map_or(String::new(), |s| {
        format!(
            ",\"rt_ref\":{{\"ion_mz\":{},\"expected_rt\":{},\"span_min\":{}}}",
            extract::jnum(s.mz),
            extract::jnum(s.rt),
            extract::jnum(s.span)
        )
    })
}

/// The shift of the file at `tol` Da, with the polarity and the m/z offset of the run in force; its line (and warning) goes to stderr.
pub(super) fn measure(
    s: &mut Sample,
    spec: Option<(Spec, f64)>,
    level: u8,
    pol: Option<i8>,
) -> Result<Option<Shift>> {
    let Some((spec, tol)) = spec else {
        return Ok(None);
    };
    s.routes.pol = pol;
    let sh = s.routes.rt_shift(spec, tol, level)?;
    s.note += &format!("{}\n", sh.line(&s.name));
    if let Some(k) = sh.warning() {
        let text = crate::error_text::catalog_text(k).unwrap_or_default();
        s.note += &format!("warning: {}: {text} ({k})\n", s.name);
    }
    Ok(Some(sh))
}

/// The answer in the reference frame, its evidence carrying the shift and what the reference showed.
pub(super) fn apply(sh: Option<&Shift>, mut a: Answer) -> Answer {
    if let Some(sh) = sh {
        a.text = shift_trace(&a.text, sh);
        a.evidence += &format!(",{}", sh.members());
    }
    a
}
