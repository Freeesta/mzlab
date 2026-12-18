//! The compound-centric result of a library match (`libmatch/1`, docs/schemi/libmatch-1.json): the hits of identity and analogue searches over a `LibSet`
//! grouped by compound (first InChIKey block, else the normalised name), with badge, evidence and the peak pairs a mirror plot draws. Built here once for the
//! Flow, the side panel and the CLI. The confidence level is not computed: the field stays null for the cascade, which reads `experimental`, `hr`, scores and peaks.

use crate::error::Result;
use crate::frag_tol::FragTol;
use crate::io::Source;
use crate::libinfo::Kind;
use crate::libset::LibSet;
use crate::search::{AnalogHit, AnalogOpts, Hit, IdentityOpts, Query, Tol};
use crate::spec::Meta;
use mzlab_picchi::sortc::SortC;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    Exact,
    Analog,
    InSilico,
}

impl Badge {
    pub fn as_str(self) -> &'static str {
        match self {
            Badge::Exact => "exact",
            Badge::Analog => "analog",
            Badge::InSilico => "in_silico",
        }
    }
    fn rank(self) -> u8 {
        self as u8
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairKind {
    Direct,
    Shifted,
    Loss,
}

impl PairKind {
    fn as_str(self) -> &'static str {
        match self {
            PairKind::Direct => "direct",
            PairKind::Shifted => "shifted",
            PairKind::Loss => "loss",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PeakPair {
    pub query_mz: f64,
    pub library_mz: f64,
    pub kind: PairKind,
}

/// One library spectrum matched to the query. `delta_mz` is query minus library precursor (the modification of an analogue), `delta_ppm` that over the
/// library precursor; `of` is the number of query peaks compared (the 32 strongest for analogues).
#[derive(Debug, Clone, PartialEq)]
pub struct SpectrumMatch {
    pub lib: u16,
    pub index: u32,
    pub accession: String,
    /// The full InChIKey of this library spectrum (the compound's own is its first block): the tab links PubChem and CompTox with it.
    pub inchikey: String,
    pub score: f64,
    pub score_kind: &'static str,
    pub reverse: f64,
    pub explained: f64,
    pub matched: usize,
    pub of: usize,
    pub direct: usize,
    pub shifted: usize,
    pub delta_ppm: f64,
    pub delta_mz: f64,
    /// The shift of an analogue named as a formula difference (`+O`, `-CH2`), empty for an identity hit or a shift no rule names (`delta::annotate_delta`, 5 mDa).
    pub delta_formula: String,
    pub adduct: String,
    pub ce: String,
    pub instrument: String,
    pub licence: String,
    /// Mask of the libraries (within the search mask) that hold this same spectrum.
    pub libs: u16,
    pub pairs: Vec<PeakPair>,
    /// Spectral entropy and cosine of the pair (identity); for an analogue the hybrid entropy and the modified cosine. The tab shows both side by side.
    pub entropy: f64,
    pub cosine: f64,
    /// Precursor and peaks of the library spectrum (intensities with maximum 1, as the query's): what the mirror plot draws.
    pub library_prec: f64,
    pub library_mz: Vec<f64>,
    pub library_it: Vec<f64>,
    /// Retention time of the query minus that of the library spectrum (minutes); only when the library states the chromatography of the query (`rthint`).
    pub drt: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Compound {
    pub inchikey14: String,
    pub name: String,
    pub formula: String,
    pub smiles: String,
    pub badge: Badge,
    pub experimental: bool,
    /// The spectra, best score first; the first is the best one.
    pub spectra: Vec<SpectrumMatch>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LibRef {
    pub index: u16,
    pub name: String,
    pub kind: &'static str,
    /// What the library says about itself (`SEC_LIBINFO`): where it comes from, its version and the SHA-256 of the file it was built from; empty when it does not say.
    /// Recorded in the result so an annotation can be reproduced.
    pub source: String,
    pub version: String,
    pub sha256: String,
    /// The chromatography the library states for its retention times, and what that means for this query: `comparable`, `different`, `library_unstated` or
    /// `query_unstated` (no retention time or no chromatography given with the query).
    pub chrom: String,
    pub rt_hint: &'static str,
}

#[derive(Debug, Clone)]
pub struct MatchParams {
    /// Precursor window of an exact match: ppm (high resolution) or Da.
    pub exact: Tol,
    pub frag: FragTol,
    /// Polarity of the libraries searched, 0 = the query's.
    pub pol: i8,
    pub mask: u16,
    pub top_compounds: usize,
    /// Search the identity window (`false` in the analogue mode: only the shifted spectra are looked for).
    pub identity: bool,
    pub analogs: bool,
    pub analog_max_delta: f64,
    pub min_matched: usize,
    /// Fewest shared peaks for an identity candidate, 0 or 1: a spectrum that only matches the precursor mass (no shared peak) is not a candidate; 0 keeps them.
    pub min_shared: usize,
    pub lib_names: Vec<String>,
    /// Retention time (minutes) and chromatography of the query: they only give a retention hint, never a filter.
    pub rt: Option<f64>,
    pub chrom: String,
}

impl MatchParams {
    pub fn new(exact: Tol, frag: FragTol, mask: u16) -> MatchParams {
        MatchParams {
            exact,
            frag,
            pol: 0,
            mask,
            top_compounds: 10,
            identity: true,
            analogs: true,
            analog_max_delta: 200.0,
            min_matched: 4,
            min_shared: 1,
            lib_names: Vec::new(),
            rt: None,
            chrom: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchResult {
    pub hr: bool,
    pub mask: u16,
    pub top_compounds: usize,
    pub libraries: Vec<LibRef>,
    pub compounds: Vec<Compound>,
    /// The query as the engine cleaned it (peaks with maximum 1): the other half of the mirror plot.
    pub query_mz: Vec<f64>,
    pub query_it: Vec<f64>,
}

impl MatchResult {
    /// The document of a query with nothing to compare (no usable peak): no compound, the libraries and the mask as asked.
    pub fn empty(p: &MatchParams) -> MatchResult {
        MatchResult {
            hr: matches!(p.exact, Tol::Ppm(_)),
            mask: p.mask,
            top_compounds: p.top_compounds.max(1),
            libraries: Vec::new(),
            compounds: Vec::new(),
            query_mz: Vec::new(),
            query_it: Vec::new(),
        }
    }
}

/// First block of the InChIKey, upper case; empty when the record has none.
fn key_block(m: &Meta) -> String {
    m.inchikey
        .chars()
        .take(14)
        .collect::<String>()
        .to_uppercase()
}

/// The name without the adduct some sources append («… [M+H]+»), case and punctuation; empty for a record with no real name («unknown…», «NA», «null»).
/// Twin of `name_key` of `mzlab-feat` `flow_level` and of `nameKey` in livelli.js: libraries disagree on keys and spelling.
fn name_key(name: &str) -> String {
    let mut w: Vec<&str> = name.split_whitespace().collect();
    let adduct = |t: &str| {
        let t = t.strip_prefix('[').unwrap_or(t).as_bytes();
        t.len() >= 2 && matches!(t[0], b'M' | b'm') && matches!(t[1], b'+' | b'-')
    };
    if w.len() > 1 && w.last().is_some_and(|t| adduct(t)) {
        w.pop();
    }
    let n: String = w
        .concat()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();
    if n.starts_with("unknown") || n == "na" || n == "null" {
        String::new()
    } else {
        n
    }
}

/// One compound: the same first InChIKey block, or the same `name_key`.
fn same_compound(a: &(String, String), b: &(String, String)) -> bool {
    (!a.0.is_empty() && a.0 == b.0) || (!a.1.is_empty() && a.1 == b.1)
}

fn spectrum_of(lib: u16, index: u32, libs: u16, meta: &Meta) -> SpectrumMatch {
    SpectrumMatch {
        lib,
        index,
        accession: meta.accession.clone(),
        inchikey: meta.inchikey.clone(),
        score: 0.0,
        score_kind: "",
        reverse: 0.0,
        explained: 0.0,
        matched: 0,
        of: 0,
        direct: 0,
        shifted: 0,
        delta_ppm: 0.0,
        delta_mz: 0.0,
        delta_formula: String::new(),
        adduct: meta.adduct.clone(),
        ce: meta.ce.clone(),
        instrument: meta.instrument.clone(),
        licence: meta.license.clone(),
        libs,
        pairs: Vec::new(),
        entropy: 0.0,
        cosine: 0.0,
        library_prec: 0.0,
        library_mz: Vec::new(),
        library_it: Vec::new(),
        drt: None,
    }
}

fn identity_match(q: &Query, h: &Hit, mut m: SpectrumMatch) -> SpectrumMatch {
    m.score = h.entropy;
    m.entropy = h.entropy;
    m.cosine = h.cosine;
    m.library_prec = h.prec;
    m.library_mz = h.spec.mz.clone();
    m.library_it = h.spec.it.clone();
    m.score_kind = "entropy";
    m.reverse = h.reverse;
    m.explained = h.explained;
    m.matched = h.pairs.len();
    m.of = q.spec.mz.len();
    m.direct = h.pairs.len();
    m.delta_mz = q.prec - h.prec;
    m.delta_ppm = m.delta_mz / h.prec * 1e6;
    m.pairs = h
        .pairs
        .iter()
        .map(|&(i, j)| PeakPair {
            query_mz: q.spec.mz[i],
            library_mz: h.spec.mz[j],
            kind: PairKind::Direct,
        })
        .collect();
    m
}

/// Tolerance (mDa) for naming the precursor shift of an analogue, the same as the Flow's default.
const DELTA_TOL_MDA: f64 = 5.0;

fn analog_match(q: &Query, h: &AnalogHit, mut m: SpectrumMatch) -> SpectrumMatch {
    let mc = &h.mc;
    let (na, nb): (f64, f64) = (mc.a_top.it.iter().sum(), mc.b_top.it.iter().sum());
    let dot: f64 = mc
        .pairs
        .iter()
        .map(|&(i, j, _)| (mc.a_top.it[i] * mc.b_top.it[j]).sqrt())
        .sum();
    let na_m: f64 = mc.pairs.iter().map(|&(i, _, _)| mc.a_top.it[i]).sum();
    m.score = mc.cosine;
    m.entropy = h.hybrid;
    m.cosine = mc.cosine;
    m.library_prec = h.prec;
    m.library_mz = h.spec.mz.clone();
    m.library_it = h.spec.it.clone();
    m.score_kind = "modified_cosine";
    m.reverse = if na_m > 0.0 && nb > 0.0 {
        dot / (na_m * nb).sqrt()
    } else {
        0.0
    };
    m.explained = if na > 0.0 { na_m / na } else { 0.0 };
    m.matched = mc.matched;
    m.of = mc.a_top.mz.len();
    m.shifted = mc.shifted;
    m.direct = mc.matched - mc.shifted;
    m.delta_mz = q.prec - h.prec;
    m.delta_ppm = m.delta_mz / h.prec * 1e6;
    m.delta_formula =
        delta::annotate_delta(m.delta_mz, DELTA_TOL_MDA).map_or_else(String::new, |d| d.formula);
    m.pairs = mc
        .pairs
        .iter()
        .map(|&(i, j, sh)| PeakPair {
            query_mz: mc.a_top.mz[i],
            library_mz: mc.b_top.mz[j],
            kind: if sh {
                PairKind::Shifted
            } else {
                PairKind::Direct
            },
        })
        .collect();
    m
}

fn lib_kind<S: Source>(set: &LibSet<S>, k: u16) -> Kind {
    set.lib(k as usize)
        .and_then(|l| l.info().kind)
        .unwrap_or(Kind::Experimental)
}

/// Searches the libraries of `p.mask` (identity in the exact window, then analogues) and groups the spectra by compound: exact first, then analogues,
/// then in silico, each by best score; at most `p.top_compounds` compounds.
pub fn match_query<S: Source>(set: &LibSet<S>, q: &Query, p: &MatchParams) -> Result<MatchResult> {
    let pol = if p.pol != 0 { p.pol } else { q.pol };
    let per = p.top_compounds.max(1) * 3;
    let io = IdentityOpts {
        prec_tol: p.exact,
        frag_da: 0.0,
        pol,
        top: per,
    };
    let hints: Vec<&'static str> = lib_refs(set, p).iter().map(|l| l.rt_hint).collect();
    let mut found: Vec<(Badge, SpectrumMatch, Meta)> = Vec::new();
    let mut add = |set: &LibSet<S>,
                   lib: u16,
                   index: u32,
                   libs: u16,
                   analog: bool,
                   f: &dyn Fn(SpectrumMatch) -> SpectrumMatch|
     -> Result<()> {
        let meta = set
            .lib(lib as usize)
            .map(|l| l.meta(index))
            .transpose()?
            .unwrap_or_default();
        let silico = lib_kind(set, lib) == Kind::InSilico;
        let badge = if silico {
            Badge::InSilico
        } else if analog {
            Badge::Analog
        } else {
            Badge::Exact
        };
        let mut base = spectrum_of(lib, index, libs, &meta);
        base.drt = rthint::delta(set, p, &hints, lib, index);
        found.push((badge, f(base), meta));
        Ok(())
    };
    let hits = if p.identity {
        set.identity(q, &io, p.frag, p.mask)?
    } else {
        Vec::new()
    };
    for h in hits {
        if h.hit.pairs.len() < p.min_shared {
            continue;
        }
        add(set, h.lib, h.index, h.libs, false, &|m| {
            identity_match(q, &h.hit, m)
        })?;
    }
    if p.analogs {
        let window = p.exact.window(q.prec).max(0.5);
        let ao = AnalogOpts {
            pol,
            max_delta: p.analog_max_delta,
            min_delta: window,
            min_matched: p.min_matched,
            top: per,
            ..AnalogOpts::default()
        };
        let ao = AnalogOpts {
            frag_da: p.frag.da,
            frag_ppm: p.frag.ppm,
            ..ao
        };
        for h in set.analogs(q, &ao, p.mask)? {
            add(set, h.lib, h.index, h.libs, true, &|m| {
                analog_match(q, &h.hit, m)
            })?;
        }
    }
    let mut compounds = group_by_compound(set, found);
    compounds.truncate(p.top_compounds.max(1));
    let libraries = lib_refs(set, p);
    Ok(MatchResult {
        hr: matches!(p.exact, Tol::Ppm(_)),
        mask: p.mask,
        top_compounds: p.top_compounds.max(1),
        libraries,
        compounds,
        query_mz: q.spec.mz.clone(),
        query_it: q.spec.it.clone(),
    })
}

/// The libraries of the set as the result lists them, with what each states about itself.
fn lib_refs<S: Source>(set: &LibSet<S>, p: &MatchParams) -> Vec<LibRef> {
    (0..set.len() as u16)
        .map(|k| {
            let info = set.lib(k as usize).map(|l| l.info());
            LibRef {
                index: k,
                name: p.lib_names.get(k as usize).cloned().unwrap_or_default(),
                kind: lib_kind(set, k).as_str(),
                source: info.map(|i| i.source.clone()).unwrap_or_default(),
                version: info.map(|i| i.version.clone()).unwrap_or_default(),
                sha256: info.map(|i| i.sha256.clone()).unwrap_or_default(),
                chrom: info.map(|i| i.chrom.clone()).unwrap_or_default(),
                rt_hint: rthint::status(p.rt, &p.chrom, info.map_or("", |i| i.chrom.as_str())),
            }
        })
        .collect()
}

/// Groups the spectra by compound and orders them: badge, then best score. A spectrum that is the same compound as members of two groups joins them
/// (as `groupOf` of livelli.js does); the compound takes the name, key and formula of the first spectrum found.
fn group_by_compound<S: Source>(
    set: &LibSet<S>,
    found: Vec<(Badge, SpectrumMatch, Meta)>,
) -> Vec<Compound> {
    // each compound with the (key block, name key) of all its members
    let mut groups: Vec<(Compound, Vec<(String, String)>)> = Vec::new();
    for (badge, sm, meta) in found {
        let k = (key_block(&meta), name_key(&meta.name));
        let exp = lib_kind(set, sm.lib) == Kind::Experimental;
        let hit: Vec<usize> = (0..groups.len())
            .filter(|&g| groups[g].1.iter().any(|m| same_compound(m, &k)))
            .collect();
        let Some(&first) = hit.first() else {
            let ik = k.0.clone();
            groups.push((
                Compound {
                    inchikey14: ik,
                    name: meta.name,
                    formula: meta.formula,
                    smiles: meta.smiles,
                    badge,
                    experimental: exp,
                    spectra: vec![sm],
                },
                vec![k],
            ));
            continue;
        };
        for &g in hit.iter().skip(1).rev() {
            let (c, keys) = groups.remove(g);
            let into = &mut groups[first];
            into.0.badge = if c.badge.rank() < into.0.badge.rank() {
                c.badge
            } else {
                into.0.badge
            };
            into.0.experimental |= c.experimental;
            into.0.spectra.extend(c.spectra);
            into.1.extend(keys);
        }
        let (c, keys) = &mut groups[first];
        if badge.rank() < c.badge.rank() {
            c.badge = badge;
        }
        c.experimental |= exp;
        c.spectra.push(sm);
        keys.push(k);
    }
    let mut compounds: Vec<Compound> = groups.into_iter().map(|g| g.0).collect();
    for c in &mut compounds {
        c.spectra.sortc_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then(a.lib.cmp(&b.lib))
                .then(a.index.cmp(&b.index))
        });
    }
    compounds.sortc_by(|a, b| {
        a.badge
            .rank()
            .cmp(&b.badge.rank())
            .then(b.spectra[0].score.total_cmp(&a.spectra[0].score))
            .then(a.name.cmp(&b.name))
    });
    compounds
}

pub(crate) mod delta;
mod ei;
mod json;
mod rthint;
pub use ei::{match_ei, EiParams};
