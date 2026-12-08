//! One name search over the molecules and the contaminant lists, tolerant to typos. A name is folded (lower case, no accents, Greek letters spelled, every
//! punctuation mark a space) and ranked: equal, starts with, starts a word, contains, then trigram similarity (sets of 3-letter pieces, as pg_trgm), ties by
//! the shorter name. The index is built once per load of the archive; an answer says its source and carries formula, SMILES and, for a list entry, adduct and m/z.

use std::collections::HashMap;

use super::Molecule;
use crate::elements::{fmt, parse_formula};
use crate::json::{round, Out, Value};

/// Smallest trigram similarity (pg_trgm's default) that makes a name a candidate; below four characters only the text rules apply.
pub const MIN_SIMILARITY: f64 = 0.3;
const MIN_FUZZY_CHARS: usize = 4;

/// One entry of a contaminant list: a name, the neutral formula, the preferred adduct and its m/z.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ListEntry {
    pub list: String,
    pub name: String,
    pub formula: String,
    pub adduct: String,
    pub mz: Option<f64>,
}

fn greek(c: char) -> Option<&'static str> {
    Some(match c {
        'α' => "alpha",
        'β' => "beta",
        'γ' => "gamma",
        'δ' => "delta",
        'ε' => "epsilon",
        'ζ' => "zeta",
        'η' => "eta",
        'θ' => "theta",
        'ι' => "iota",
        'κ' => "kappa",
        'λ' => "lambda",
        'μ' | 'µ' => "mu",
        'ν' => "nu",
        'ξ' => "xi",
        'ο' => "omicron",
        'π' => "pi",
        'ρ' => "rho",
        'σ' | 'ς' => "sigma",
        'τ' => "tau",
        'υ' => "upsilon",
        'φ' => "phi",
        'χ' => "chi",
        'ψ' => "psi",
        'ω' => "omega",
        _ => return None,
    })
}

fn plain(c: char) -> char {
    match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'è'..='ë' | 'ē' | 'ę' | 'ě' => 'e',
        'ì'..='ï' | 'ī' => 'i',
        'ñ' | 'ń' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ő' => 'o',
        'ù'..='ü' | 'ū' | 'ů' | 'ű' => 'u',
        'ý' | 'ÿ' => 'y',
        'š' | 'ś' => 's',
        'ž' | 'ź' | 'ż' => 'z',
        'ł' => 'l',
        'ß' => 's',
        _ => c,
    }
}

/// The folded form of a name: lower case, accents off, Greek letters spelled out, every run of other characters one space (hyphen and space are the same).
pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut gap = true;
    for c in s.chars().flat_map(char::to_lowercase) {
        if let Some(g) = greek(c) {
            out.push_str(g);
            gap = false;
            continue;
        }
        let c = plain(c);
        if c.is_alphanumeric() {
            out.push(c);
            gap = false;
        } else if !gap {
            out.push(' ');
            gap = true;
        }
    }
    out.truncate(out.trim_end().len());
    out
}

/// The sorted trigrams of a folded text (each word padded with two spaces before and one after).
fn trigrams(t: &str) -> Vec<u64> {
    let mut v = Vec::new();
    for w in t.split(' ').filter(|w| !w.is_empty()) {
        let c: Vec<u64> = [' ', ' ']
            .iter()
            .chain(w.chars().collect::<Vec<_>>().iter())
            .chain([' '].iter())
            .map(|&x| u64::from(x as u32))
            .collect();
        v.extend(c.windows(3).map(|g| (g[0] << 42) | (g[1] << 21) | g[2]));
    }
    crate::sortc::slice_ord(&mut v);
    v.dedup();
    v
}

#[derive(Clone, Copy, PartialEq)]
enum Item {
    Mol(usize),
    List(usize),
}

struct Form {
    item: Item,
    text: String,
    tri: usize,
}

/// The index of every name and synonym of the molecules and of every name of the list entries.
#[derive(Default)]
pub struct Names {
    forms: Vec<Form>,
    post: HashMap<u64, Vec<u32>>,
}

/// «dibutilftalato (DBP)»: the whole name, the part before the bracket and the text inside it are three ways to write one entry.
fn list_forms(n: &str) -> Vec<String> {
    let mut v = vec![fold(n)];
    if let Some((h, rest)) = n
        .trim_end()
        .strip_suffix(')')
        .and_then(|x| x.rsplit_once('('))
    {
        v.extend([fold(h), fold(rest)]);
    }
    v.retain(|f| !f.is_empty());
    v.dedup();
    v
}

impl Names {
    pub fn build(ms: &[Molecule], lists: &[ListEntry]) -> Names {
        let mut n = Names::default();
        for (k, m) in ms.iter().enumerate() {
            for s in std::iter::once(&m.name).chain(&m.synonyms) {
                n.add(Item::Mol(k), fold(s));
            }
        }
        for (k, e) in lists.iter().enumerate() {
            for f in list_forms(&e.name) {
                n.add(Item::List(k), f);
            }
        }
        n
    }

    fn add(&mut self, item: Item, text: String) {
        if text.is_empty() {
            return;
        }
        let t = trigrams(&text);
        let id = self.forms.len() as u32;
        for g in &t {
            self.post.entry(*g).or_default().push(id);
        }
        self.forms.push(Form {
            item,
            text,
            tri: t.len(),
        });
    }
}

/// 0 equal, 1 starts with, 2 starts a word, 3 contains (the text, or every word of it), None when absent.
fn tier(name: &str, w: &str) -> Option<u8> {
    if let Some(i) = name.find(w) {
        return Some(if name == w {
            0
        } else if i == 0 {
            1
        } else if name.as_bytes()[i - 1] == b' ' {
            2
        } else {
            3
        });
    }
    (w.contains(' ') && w.split(' ').all(|t| name.contains(t))).then_some(3)
}

/// One answer: the item, the rank (0-3 text, 4 similarity only, 5 formula, 6 mass), the similarity and the error in ppm of a mass.
struct Hit {
    item: Item,
    rank: u8,
    sim: f64,
    ppm: f64,
}

/// The Hill form of a list formula (`C2H4Ox1`: a repeat count written as a suffix is expanded first).
fn list_formula(f: &str) -> String {
    let (head, n) = match f.rsplit_once('x') {
        Some((h, n)) if !h.is_empty() && n.parse::<u64>().is_ok() => {
            (h, n.parse::<u64>().unwrap_or(1))
        }
        _ => (f, 1),
    };
    parse_formula(head).map_or_else(
        |_| f.to_string(),
        |p| fmt(&p.into_iter().map(|(e, c)| (e, c * n)).collect::<Vec<_>>()),
    )
}

/// The best `limit` hits for `q`: a number is a mass or m/z (within `ppm`), a formula is the same formula in both sources, any text is searched by name.
pub fn search(
    names: &Names,
    ms: &[Molecule],
    lists: &[ListEntry],
    q: &str,
    limit: usize,
    ppm: f64,
) -> Vec<Out> {
    let q = q.trim();
    let mut hits: Vec<Hit> = Vec::new();
    if let Some(x) = q.parse::<f64>().ok().filter(|x| x.is_finite() && *x > 0.0) {
        let near = |v: f64| (x - v).abs() <= v * ppm * 1e-6;
        let err = |v: f64| (x - v).abs() / v * 1e6;
        for (k, m) in ms.iter().enumerate().filter(|(_, m)| near(m.mass)) {
            hits.push(Hit {
                item: Item::Mol(k),
                rank: 6,
                sim: 0.0,
                ppm: err(m.mass),
            });
        }
        for (k, e) in lists
            .iter()
            .enumerate()
            .filter(|(_, e)| e.mz.is_some_and(near))
        {
            hits.push(Hit {
                item: Item::List(k),
                rank: 6,
                sim: 0.0,
                ppm: err(e.mz.unwrap_or(1.0)),
            });
        }
    } else {
        let hill = parse_formula(q)
            .ok()
            .filter(|f| f.iter().any(|(e, _)| e == "C") || f.len() > 1)
            .map(|f| fmt(&f));
        if let Some(h) = hill {
            let same = (0..ms.len()).filter(|&k| ms[k].formula == h).map(Item::Mol);
            let same_l = (0..lists.len())
                .filter(|&k| list_formula(&lists[k].formula) == h)
                .map(Item::List);
            hits.extend(same.chain(same_l).map(|item| Hit {
                item,
                rank: 5,
                sim: 1.0,
                ppm: 0.0,
            }));
        }
        text_hits(names, &fold(q), &mut hits);
    }
    let name_of = |i: Item| match i {
        Item::Mol(k) => ms[k].name.encode_utf16().count(),
        Item::List(k) => lists[k].name.encode_utf16().count(),
    };
    // formula and mass hits come first (by their error), then the text by tier, similarity and the shorter name
    crate::sortc::slice_by(&mut hits, |a, b| {
        (a.rank < 5)
            .cmp(&(b.rank < 5))
            .then(a.rank.cmp(&b.rank))
            .then(a.ppm.total_cmp(&b.ppm))
            .then(b.sim.total_cmp(&a.sim))
            .then(name_of(a.item).cmp(&name_of(b.item)))
    });
    let mut seen = std::collections::HashSet::new();
    hits.retain(|h| {
        seen.insert(match h.item {
            Item::Mol(k) => k * 2,
            Item::List(k) => k * 2 + 1,
        })
    });
    hits.truncate(limit);
    hits.iter().map(|h| out(h, ms, lists)).collect()
}

/// The text hits of a folded query: every form that holds it, and every form with a similar enough set of trigrams; one hit per item, its best form.
fn text_hits(names: &Names, w: &str, hits: &mut Vec<Hit>) {
    if w.chars().count() < 2 {
        return;
    }
    let qt = trigrams(w);
    // shared trigram counts per form, in a plain array (a hash map was the slow part); only the forms that share one are visited
    let mut shared = vec![0u16; names.forms.len()];
    let mut touched: Vec<u32> = Vec::new();
    if w.chars().count() >= MIN_FUZZY_CHARS {
        for g in &qt {
            for &f in names.post.get(g).map_or(&[][..], Vec::as_slice) {
                if shared[f as usize] == 0 {
                    touched.push(f);
                }
                shared[f as usize] += 1;
            }
        }
    }
    let sim = |id: usize| {
        let s = f64::from(shared[id]);
        s / (qt.len() as f64 + names.forms[id].tri as f64 - s)
    };
    let mut best: Vec<(Item, u8, f64, usize)> = Vec::new();
    let mut at: HashMap<usize, usize> = HashMap::new();
    let mut take = |t: u8, s: f64, f: &Form| {
        let cand = (f.item, t, s, f.text.len());
        let key = match f.item {
            Item::Mol(k) => k * 2,
            Item::List(k) => k * 2 + 1,
        };
        match at.get(&key) {
            Some(&i) => {
                let b = &best[i];
                if (t, -s, f.text.len() as f64) < (b.1, -b.2, b.3 as f64) {
                    best[i] = cand;
                }
            }
            None => {
                at.insert(key, best.len());
                best.push(cand);
            }
        }
    };
    for (id, f) in names.forms.iter().enumerate() {
        if let Some(t) = tier(&f.text, w) {
            take(t, sim(id), f);
        }
    }
    for &id in &touched {
        let (id, s) = (id as usize, sim(id as usize));
        let f = &names.forms[id];
        if s >= MIN_SIMILARITY && tier(&f.text, w).is_none() {
            take(4, s, f);
        }
    }
    hits.extend(best.into_iter().map(|(item, rank, sim, _)| Hit {
        item,
        rank,
        sim,
        ppm: 0.0,
    }));
}

fn out(h: &Hit, ms: &[Molecule], lists: &[ListEntry]) -> Out {
    let mut j = Out::default();
    let (kind, id, name, formula, smiles, source, adduct, mz, m) = match h.item {
        Item::Mol(k) => {
            let m = &ms[k];
            (
                "molecule",
                Some(&m.id),
                &m.name,
                m.formula.clone(),
                m.smiles.clone(),
                m.origin.kind.clone(),
                None,
                None,
                Some(m.mass),
            )
        }
        Item::List(k) => {
            let e = &lists[k];
            let ad = (!e.adduct.is_empty()).then_some(e.adduct.clone());
            (
                "list",
                None,
                &e.name,
                list_formula(&e.formula),
                None,
                e.list.clone(),
                ad,
                e.mz,
                None,
            )
        }
    };
    j.raw("{\"adduct\":");
    match adduct {
        Some(a) => j.str(&a),
        None => j.raw("null"),
    };
    j.raw(",\"formula\":").str(&formula).raw(",\"id\":");
    match id {
        Some(i) => j.str(i),
        None => j.raw("null"),
    };
    j.raw(",\"kind\":").str(kind).raw(",\"mass\":").opt(m);
    j.raw(",\"mz\":").opt(mz.map(|x| round(x, 6)));
    j.raw(",\"name\":").str(name).raw(",\"score\":");
    j.num(if h.rank >= 5 {
        h.ppm
    } else {
        f64::from(h.rank)
    });
    j.raw(",\"similarity\":")
        .num(round(h.sim, 3))
        .raw(",\"smiles\":");
    match smiles {
        Some(s) => j.str(&s),
        None => j.raw("null"),
    };
    j.raw(",\"source\":").str(&source).raw("}");
    j
}

/// The entries of a `contaminanti.json` document (`{"lists":[{"name","items":[{"name","formula","adduct","mz"}]}]}`), one per name and formula with the adduct that
/// is most often seen first.
pub fn entries_of(v: &Value) -> Vec<ListEntry> {
    let rank = |a: &str| {
        ["[M+H]+", "[M-H]-", "[M]+", "[M]-"]
            .iter()
            .position(|x| *x == a)
            .unwrap_or(9)
    };
    let mut out: Vec<ListEntry> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    let lists = if v.arr().is_empty() {
        v.get("lists").map_or(&[][..], Value::arr)
    } else {
        v.arr()
    };
    for l in lists {
        let lname = l
            .get("name")
            .or_else(|| l.get("id"))
            .and_then(Value::str)
            .unwrap_or("");
        for it in l.get("items").map_or(&[][..], Value::arr) {
            let s = |k: &str| it.get(k).and_then(Value::str).unwrap_or("").to_string();
            let e = ListEntry {
                list: lname.to_string(),
                name: s("name"),
                formula: s("formula"),
                adduct: s("adduct"),
                mz: it.get("mz").and_then(Value::f64),
            };
            if e.name.is_empty() || e.formula.is_empty() {
                continue;
            }
            let key = format!("{}|{}|{}", e.list, e.name, e.formula);
            match at.get(&key) {
                Some(&i) if rank(&e.adduct) < rank(&out[i].adduct) => out[i] = e,
                Some(_) => {}
                None => {
                    at.insert(key, out.len());
                    out.push(e);
                }
            }
        }
    }
    out
}
