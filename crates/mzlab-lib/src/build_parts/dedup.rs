//! Build-time merging of duplicates (`BuildOpts::dedup`): a spectrum whose compound, polarity, precursor (0.001) and six highest peaks (0.01 Da)
//! repeat one already added is left out, so a public package ships each measured spectrum once. Same key as the `libset` sidecar, with the
//! normalised name standing in for a missing InChIKey; a spectrum with neither is always kept.
//! Only the native builder of the packages (CI, `--example build --dedup`) merges: in the `.wasm` the option keeps nothing apart, so the
//! libraries module stays under its cap (user imports never ask for it).

use crate::spec::Spectrum;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::Dedup;

/// The `.wasm` stand-in: never a repeat.
#[cfg(target_arch = "wasm32")]
#[derive(Default)]
pub(crate) struct Dedup;

#[cfg(target_arch = "wasm32")]
impl Dedup {
    pub(crate) fn repeats(&mut self, _s: &Spectrum, _rec: &[u8]) -> bool {
        false
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::Spectrum;
    use crate::libinfo::inchikey14;
    use crate::libset::top_peaks_hash;
    use crate::util::{le_u16, le_u32};
    use std::collections::HashSet;

    #[derive(Default)]
    pub(crate) struct Dedup {
        seen: HashSet<(u64, i8, i64, u64)>,
        mz: Vec<u32>,
        it: Vec<u16>,
    }

    impl Dedup {
        /// `true` when `s` (with `rec`, its record as `record_into` wrote it) repeats a spectrum already seen.
        pub(crate) fn repeats(&mut self, s: &Spectrum, rec: &[u8]) -> bool {
            let who = match inchikey14(&s.meta.inchikey) {
                0 => name_hash(&s.meta.name),
                h => h,
            };
            if who == 0 {
                return false;
            }
            let n = le_u16(rec, 32) as usize;
            self.mz.clear();
            self.it.clear();
            for j in 0..n {
                self.mz.push(le_u32(rec, 34 + j * 6));
                self.it.push(le_u16(rec, 34 + j * 6 + 4));
            }
            let key = (
                who,
                s.pol,
                (s.prec * 1000.0).round() as i64,
                top_peaks_hash(&self.mz, &self.it),
            );
            !self.seen.insert(key)
        }
    }

    /// FNV-1a of the name in lower case with spaces collapsed; 0 for an empty name. The top bit keeps it apart from InChIKey hashes.
    fn name_hash(name: &str) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut any = false;
        for w in name.split_whitespace() {
            if any {
                h ^= b' ' as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
            any = true;
            for c in w.chars().flat_map(char::to_lowercase) {
                let mut b = [0u8; 4];
                for x in c.encode_utf8(&mut b).bytes() {
                    h ^= x as u64;
                    h = h.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
        }
        if any {
            h | 1 << 63
        } else {
            0
        }
    }
}
