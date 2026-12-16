//! `lr_meth_put` and `lr_meth_remove`: a Thermo `.meth` picked in «Load method» is a method of the session, listed after the `.dam` ones (the site's `lr_meth_put`).
//! The engine reads the file itself (the app has no readers module); `lab_sync` keeps these through a reload of the `.dam` ones.

use super::*;

impl State {
    pub(crate) fn lab_meth(&self, eng: &mut Eng, op: &str, p: &Value) -> Result<Answer> {
        let name = p["name"].as_str().unwrap_or("");
        eng.labs.retain(|(l, _)| l.name != name);
        if op == "lr_meth_put" {
            let fid = p["fid"].as_u64().unwrap_or(0) as u32;
            let bytes = std::fs::read(&self.picked(fid)?.path).map_err(|e| io_error(&e))?;
            let size = bytes.len() as u64;
            eng.labs.push((Lab::read(name, bytes), size));
        }
        let mut o = Out::default();
        o.raw("[");
        for (i, (l, size)) in eng.labs.iter().enumerate() {
            o.raw(if i > 0 { "," } else { "" });
            l.write_listed(*size, &mut o);
        }
        o.raw("]");
        text(o.0)
    }
}
