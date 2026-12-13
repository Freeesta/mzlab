//! The scan table of an mzML whose fingerprints are still being taken: `prepare_late` and the pieces `upload::prepare` shares with it.

use super::source_head;
use crate::json::Out;
use crate::mzidx::ScanTable;
use crate::scantable::Table;
#[cfg(not(target_arch = "wasm32"))]
use {
    super::{fingerprint, not_mzml, Passata},
    crate::error::{Error, Result},
    crate::idxread::ReadAt,
    crate::scantable,
    crate::window::Windowed,
};

/// The `source` object of the metadata of an mzML.
pub(super) fn source_text(
    name: &str,
    size: u64,
    probe: &str,
    sha256: &str,
    losses: crate::readers::Losses,
) -> String {
    let mut source = Out::default();
    source_head(&mut source, name, size, probe, sha256);
    if losses.partial() {
        source.raw(r#","lost":"#);
        crate::json::write_value(&mut source, &losses.note());
    }
    source.raw("}");
    source.0
}

pub(super) fn table_with(mut t: Table, source_json: String) -> ScanTable {
    let (json, c) = t.drain_json();
    let run = t.run_json();
    ScanTable {
        level: c.level,
        polarity: c.polarity,
        rt: c.rt,
        tic: c.tic,
        scans_json: json.into_bytes(),
        source_json,
        run_json: run,
        hr1: t.hr1,
        declared: t.declared,
    }
}

/// Native only: the scan table of an mzML (its `source_json` still empty) and the function that gives the `source` object once the fingerprints,
/// which a second thread takes from `r2` meanwhile, are done: `mzidx::build_mzml_late` asks for it only when it writes the metadata.
#[cfg(not(target_arch = "wasm32"))]
pub fn prepare_late<R: ReadAt, R2: ReadAt + Send + 'static>(
    r: &mut R,
    mut r2: R2,
    size: u64,
    name: &str,
) -> Result<(ScanTable, impl FnMut() -> Result<String> + use<R, R2>)> {
    not_mzml::refuse(r, size, name)?;
    let prints =
        std::thread::spawn(move || fingerprint(&mut r2, size, Passata::without_sha1(size)));
    let t = scantable::read(&mut Windowed::new(r, size), size)?;
    let losses = crate::readers::Losses::of(t.declared, t.rows.len(), crate::readers::TRUNCATED);
    let name = name.to_string();
    let mut prints = Some(prints);
    Ok((table_with(t, String::new()), move || {
        let h = prints
            .take()
            .ok_or_else(|| Error::new("error.workStopped").with("detail", "hash"))?;
        let (sha256, _, probe) = h
            .join()
            .unwrap_or_else(|_| Err(Error::new("error.workStopped").with("detail", "hash")))?;
        Ok(source_text(&name, size, &probe, &sha256, losses))
    }))
}
