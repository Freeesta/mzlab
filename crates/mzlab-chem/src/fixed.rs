//! GFN2-xTB single points of N, N+1 and N-1 on a geometry given as it is (no embedding, no change of any coordinate): atomic charges and the condensed Fukui
//! indices of Draw (`fukui-fixed/1`). The 3D gate (`mzlab_feat::chem` `fukui_3d`) checks the record before; here the caller passes atomic numbers and Å.

use crate::fukui::Fukui;
use crate::mol3d::symbol;
use crate::react::ENGINE;
use crate::xtb::{alpb, System};
use mzlab_core::error::{Error, Result};
use mzlab_core::json::{round, Out};

/// `fukui-fixed/1` of a neutral closed-shell molecule; `water` is the ALPB solvent, off for the gas phase. The three states share the geometry
/// and the method. A state that does not converge is an error, not a value: `error.chem.scc`.
pub fn fukui_fixed_json(el: &[u8], xyz: &[[f64; 3]], water: bool) -> Result<String> {
    if el.is_empty() || el.len() != xyz.len() || xyz.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Error::new("error.chem.opts").with("field", "geometry"));
    }
    let sys = System::new(el, xyz, water.then_some(&alpb::WATER))?;
    if sys.electrons() % 2 == 1 {
        return Err(Error::new("error.chem.charge").with("charge", "0"));
    }
    let n = sys.solve(0, None)?;
    let c = sys.solve(1, Some(&n.guess))?;
    let a = sys.solve(-1, Some(&n.guess))?;
    if ![n.converged, c.converged, a.converged].iter().all(|&b| b) {
        return Err(Error::new("error.chem.scc").with("reason", "N, N+1 or N-1 did not converge"));
    }
    let f = Fukui::from_charges(&n.q, &a.q, &c.q);
    let mut o = Out::default();
    o.raw("{\"format\":\"fukui-fixed\",\"version\":1,\"engine\":")
        .str(ENGINE)
        .raw(",\"method\":\"GFN2-xTB\",\"solvent\":")
        .str(if water { "water" } else { "none" })
        .raw(",\"atoms\":[");
    for (i, &z) in el.iter().enumerate() {
        o.raw(if i > 0 { "," } else { "" })
            .raw(&format!("{{\"i\":{i},\"el\":"))
            .str(symbol(z))
            .raw(",\"q\":[")
            .num(round(n.q[i], 6))
            .raw(",")
            .num(round(c.q[i], 6))
            .raw(",")
            .num(round(a.q[i], 6))
            .raw("],\"f_plus\":")
            .num(round(f.f_plus[i], 6))
            .raw(",\"f_zero\":")
            .num(round(f.f_zero[i].unwrap_or(0.0), 6))
            .raw(",\"f_minus\":")
            .num(round(f.f_minus[i], 6))
            .raw("}");
    }
    o.raw("],\"energy_eh\":[")
        .num(round(n.energy, 8))
        .raw(",")
        .num(round(c.energy, 8))
        .raw(",")
        .num(round(a.energy, 8))
        .raw("],\"scc\":{\"iterations\":[")
        .raw(&format!(
            "{},{},{}",
            n.iterations, c.iterations, a.iterations
        ))
        .raw("]}}");
    Ok(o.0)
}
