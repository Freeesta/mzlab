//! What a read of a `.wiff` pair left out of a sample (`Reader::losses`): the blocks cut by the end of the `.wiff.scan` (`Record::cut`), the blocks with
//! no scan head where the index row says points (`Record::damaged`), the damaged scan blocks (`scan::Block::Damaged`: bytes that contradict their head, an unknown version, a TOF block),
//! the index rows that place no block (`idx::place`) and the MRM cycles with a NaN or infinite cps (`chromatograms::Cycles`).

use super::reader::WiffReader;
use crate::error::{Error, Result};
use crate::readers::{Losses, Reader, DAMAGED, TRUNCATED};

/// The method says experiment `e` acquires cycles of transitions or ions (MRM, SIM): its blocks are values, never scans.
fn cycles(w: &super::Wiff, e: usize) -> bool {
    let code = w.experiments.get(e).and_then(|x| x.code);
    code.and_then(super::modes::mode)
        .is_some_and(|m| m.output != super::modes::Output::Spettro)
}

impl WiffReader {
    /// Spectra for a sample with scans; MRM cycles (`Losses::in_cycles`) for an MRM sample that lost some, which has no spectra to count.
    pub(super) fn losses_of(&mut self, c: usize) -> Result<Losses> {
        let (cut, n, len) = (self.missing(c), self.index(c)?.len(), self.scan_len);
        self.chromatograms(c)?;
        // streams of the `.wiff` itself past a cut of the copy (`container_partial`): never counted as spectra, they are told in their own unit
        let (ole_lost, ole_all) = (self.ole.lost_streams(), self.ole.paths_list().count());
        let p = self.ready(c)?;
        let rows = p.w.records.iter().zip(&p.counts);
        let bad = p.damaged
            + p.w.unplaced
            + p.cycles.damaged
            + rows
                // the row of an MRM or SIM cycle holds its highest value there, not a point count: such a block has no scan head and is whole
                .filter(|(r, k)| {
                    !r.cut(len) && !cycles(&p.w, r.experiment) && r.damaged(k.is_some())
                })
                .count();
        let cause = if cut > 0 { TRUNCATED } else { DAMAGED };
        // an MRM sample (cycles, no spectra) counts its cycles; a whole one stays `complete(0)`, as every record of it was before cycles were counted
        if n == 0 && p.damaged == 0 && p.cycles != Default::default() && cut + bad > 0 {
            return Ok(Losses::of(p.cycles.read + cut + bad, p.cycles.read, cause).in_cycles());
        }
        // the scans are whole but the cut copy lost streams of its own (sample tables, method, traces): that loss is what is told
        if cut + bad == 0 && ole_lost > 0 {
            return Ok(
                Losses::of(ole_all, ole_all.saturating_sub(ole_lost), TRUNCATED).in_streams(),
            );
        }
        Ok(Losses::of(n + cut + bad, n, cause))
    }
}

/// What `build` of one injection gave: a damaged injection (`err.file.wiff*`: every block damaged, a block that cannot be decoded) keeps that error as its
/// refusal (`readable`, `Reader::refused`) and is `Ok` here, so the other injections of the pair still open and convert; any other error (memory, a read
/// that fails) is the caller's.
pub(super) fn isolate(built: Result<()>, failure: &mut Option<Error>) -> Result<()> {
    match built {
        Err(e) if e.key.starts_with("err.file.wiff") => {
            *failure = Some(e);
            Ok(())
        }
        r => r,
    }
}
