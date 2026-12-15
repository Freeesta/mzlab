//! Reader of the V3000 connection table (`M  V30` lines, `-` continuations): atoms with `CHG`/`RAD`/`MASS`, bonds with `CFG`, and the
//! enhanced-stereo collections `MDLV30/STERAC`, `STEREL`, `STEABS`. Other blocks (S-groups, queries) are skipped; query atoms are refused.

use crate::codec::MolError;
use crate::model::GroupKind;
use crate::molfile::{fail, implicit_h, Draft, DraftAtom, DraftBond, Wedge};
use crate::molfile_v2000::{charge, symbol};
use std::collections::{HashMap, HashSet};

/// Whitespace-separated tokens, keeping `( ... )` groups whole.
fn tokens(s: &str) -> Vec<String> {
    let (mut out, mut cur, mut depth) = (Vec::new(), String::new(), 0);
    for c in s.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if c.is_whitespace() && depth == 0 {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The `V30` lines with continuations joined, without the `M  V30 ` prefix.
fn logical_lines(lines: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut open = String::new();
    for l in lines.iter().filter(|l| l.starts_with("M  V30")) {
        let body = l[6..].trim();
        match body.strip_suffix('-') {
            Some(head) => {
                open.push_str(head);
                open.push(' ');
            }
            None => {
                open.push_str(body);
                out.push(std::mem::take(&mut open));
            }
        }
    }
    out
}

fn number<T: std::str::FromStr>(t: &str) -> Result<T, MolError> {
    t.parse()
        .map_err(|_| fail(format!("{t:?} is not a number")))
}

/// `KEY=value` tokens of a line.
fn props(toks: &[String]) -> HashMap<&str, &str> {
    toks.iter().filter_map(|t| t.split_once('=')).collect()
}

pub(crate) fn read_v3000(lines: &[&str]) -> Result<Draft, MolError> {
    let mut ids: HashMap<usize, usize> = HashMap::new();
    let mut atoms = Vec::new();
    let mut raw_bonds: Vec<Vec<String>> = Vec::new();
    let mut collections = Vec::new();
    let mut raw_groups: Vec<Vec<String>> = Vec::new();
    let mut stars: HashSet<usize> = HashSet::new();
    let mut block = "";
    let mut counts = None;
    for l in logical_lines(lines) {
        let t = tokens(&l);
        if t.first().map(String::as_str) == Some("COUNTS") {
            counts = Some((
                number::<usize>(t.get(1).map_or("", String::as_str))?,
                number::<usize>(t.get(2).map_or("", String::as_str))?,
            ));
        }
        match (t.first().map(String::as_str), t.get(1).map(String::as_str)) {
            (Some("BEGIN"), Some(b)) => {
                block = match b {
                    "ATOM" => "ATOM",
                    "BOND" => "BOND",
                    "COLLECTION" => "COLLECTION",
                    "SGROUP" => "SGROUP",
                    _ => "",
                }
            }
            (Some("END"), _) => block = "",
            _ => match block {
                "ATOM" => {
                    // `atom` first: it refuses a line too short to have an index
                    let a = atom(&t)?;
                    if a.el == "*" {
                        // the open end of a variable attachment: not an atom of the molecule
                        stars.insert(number(&t[0])?);
                        continue;
                    }
                    ids.insert(number(&t[0])?, atoms.len());
                    atoms.push(a);
                }
                "BOND" => raw_bonds.push(t),
                "COLLECTION" => collections.extend(collection(&t, &ids)?),
                "SGROUP" => raw_groups.push(t),
                _ => {}
            },
        }
    }
    if atoms.is_empty() {
        return Err(fail("the V3000 file has no atoms"));
    }
    let (bonds, variable) = read_bonds(&raw_bonds, &ids, &stars)?;
    // a star that no ENDPTS bond uses is a query atom: refuse it as before
    if variable.len() != stars.len() {
        return Err(fail("a `*` atom is not the open end of an ENDPTS bond"));
    }
    // a file cut short must not read as a smaller molecule
    let held = (atoms.len() + stars.len(), raw_bonds.len());
    if let Some((na, nb)) = counts.filter(|c| *c != held) {
        return Err(fail(format!(
            "the V3000 counts line says {na} atoms and {nb} bonds, the blocks hold {} and {}",
            held.0, held.1
        )));
    }
    let stated_h = stated_hydrogens(&raw_groups, &ids)?;
    Ok(Draft {
        atoms,
        bonds,
        collections,
        stated_h,
        variable,
    })
}

/// The bonds, and the variable attachments among them (see `endpts`).
#[allow(clippy::type_complexity)]
fn read_bonds(
    raw: &[Vec<String>],
    ids: &HashMap<usize, usize>,
    stars: &HashSet<usize>,
) -> Result<(Vec<DraftBond>, Vec<(usize, Vec<usize>)>), MolError> {
    let (mut bonds, mut variable) = (Vec::new(), Vec::new());
    for t in raw {
        match endpts(t, ids, stars)? {
            Some((joined, sub, ends)) => {
                bonds.push(bond(&joined, ids)?);
                variable.push((sub, ends));
            }
            None => bonds.push(bond(t, ids)?),
        }
    }
    Ok((bonds, variable))
}

/// The hydrogens the `MRV_IMPLICIT_H` data groups state, as (0-based atom, count).
fn stated_hydrogens(
    groups: &[Vec<String>],
    ids: &HashMap<usize, usize>,
) -> Result<Vec<(usize, u32)>, MolError> {
    let mut stated_h = Vec::new();
    for t in groups {
        let p = props(t);
        let field = p.get("FIELDNAME").copied().unwrap_or("");
        let Some(h) = implicit_h(field, p.get("FIELDDATA").copied().unwrap_or(""))? else {
            continue;
        };
        let list = p.get("ATOMS").copied().unwrap_or("");
        let list = list.trim_matches(|c| c == '(' || c == ')');
        for id in list.split_whitespace().skip(1) {
            if let Some(&a) = id.parse().ok().and_then(|id: usize| ids.get(&id)) {
                stated_h.push((a, h));
            }
        }
    }
    Ok(stated_h)
}

/// A bond line with `ENDPTS=(k a1 .. ak) ATTACH=ANY`: the same line with the star atom replaced by the first end point (the real bond the
/// graph keeps), the substituent and all the end points as 0-based atoms. None for a line without ENDPTS.
#[allow(clippy::type_complexity)]
fn endpts(
    t: &[String],
    ids: &HashMap<usize, usize>,
    stars: &HashSet<usize>,
) -> Result<Option<(Vec<String>, usize, Vec<usize>)>, MolError> {
    if t.len() < 4 {
        return Ok(None);
    }
    let p = props(&t[4..]);
    let Some(list) = p.get("ENDPTS") else {
        return Ok(None);
    };
    if p.get("ATTACH").copied() != Some("ANY") {
        return Err(fail("ENDPTS needs ATTACH=ANY"));
    }
    let nums: Vec<usize> = list
        .trim_matches(|c| c == '(' || c == ')')
        .split_whitespace()
        .map(number)
        .collect::<Result<_, _>>()?;
    let (&k, raw_ends) = nums
        .split_first()
        .ok_or_else(|| fail("empty ENDPTS list"))?;
    if k != raw_ends.len() || k < 2 {
        return Err(fail("ENDPTS count does not match its list or is below 2"));
    }
    let (a, b): (usize, usize) = (number(&t[2])?, number(&t[3])?);
    let sub = match (stars.contains(&a), stars.contains(&b)) {
        (true, false) => b,
        (false, true) => a,
        _ => return Err(fail("an ENDPTS bond joins one star atom to one atom")),
    };
    let at = |id: &usize| {
        ids.get(id)
            .copied()
            .ok_or_else(|| fail(format!("ENDPTS names unknown atom {id}")))
    };
    let ends = raw_ends.iter().map(at).collect::<Result<Vec<_>, _>>()?;
    let sub_i = at(&sub)?;
    if ends.contains(&sub_i) {
        return Err(fail("an ENDPTS end point is the substituent itself"));
    }
    let mut joined = t.to_vec();
    joined[2] = sub.to_string();
    joined[3] = raw_ends[0].to_string();
    Ok(Some((joined, sub_i, ends)))
}

fn atom(t: &[String]) -> Result<DraftAtom, MolError> {
    if t.len() < 5 {
        return Err(fail(format!("atom line {t:?} is too short")));
    }
    let (el, iso, query) = symbol(&t[1]);
    let p = props(&t[5..]);
    let rad = match p.get("RAD").copied() {
        Some("1" | "3") => 2,
        Some("2") => 1,
        _ => 0,
    };
    Ok(DraftAtom {
        el,
        iso: match p.get("MASS") {
            Some(m) => number::<f64>(m)?.round() as u16,
            None => iso,
        },
        chg: match p.get("CHG") {
            Some(v) => charge(number(v)?, number::<usize>(&t[0]).unwrap_or(1).max(1) - 1)?,
            None => 0,
        },
        rad,
        valence: match p.get("VAL").map(|v| number::<i32>(v)) {
            Some(Ok(-1)) => Some(0),
            Some(Ok(v)) if (1..=14).contains(&v) => Some(v as u8),
            _ => None,
        },
        xyz: [number(&t[2])?, number(&t[3])?, number(&t[4])?],
        query,
    })
}

fn bond(t: &[String], ids: &HashMap<usize, usize>) -> Result<DraftBond, MolError> {
    if t.len() < 4 {
        return Err(fail(format!("bond line {t:?} is too short")));
    }
    let find = |s: &String| -> Result<usize, MolError> {
        ids.get(&number::<usize>(s)?)
            .copied()
            .ok_or_else(|| fail(format!("bond names unknown atom {s}")))
    };
    let (a, b) = (find(&t[2])?, find(&t[3])?);
    let (order, query) = match number::<u8>(&t[1])? {
        o @ 1..=3 => (o, 0),
        4 => (0, 0),
        o => (1, i32::from(o).max(1)),
    };
    let cfg = props(&t[4..]).get("CFG").copied();
    let wedge = match (order, cfg) {
        (1, Some("1")) => Wedge::Up,
        (1, Some("3")) => Wedge::Down,
        (1 | 2, Some("2")) => Wedge::Either,
        _ => Wedge::None,
    };
    Ok(DraftBond {
        a,
        b,
        order,
        wedge,
        arom: order == 0,
        query,
        multi_wedge: order != 1 && matches!(cfg, Some("1" | "3")),
    })
}

/// `MDLV30/STERAC1 ATOMS=(2 1 3)` and its relatives; other collections give nothing.
fn collection(
    t: &[String],
    ids: &HashMap<usize, usize>,
) -> Result<Option<(GroupKind, Vec<usize>)>, MolError> {
    let Some(name) = t.first().and_then(|n| n.strip_prefix("MDLV30/")) else {
        return Ok(None);
    };
    let kind = if name.starts_with("STERAC") {
        GroupKind::And
    } else if name.starts_with("STEREL") {
        GroupKind::Or
    } else if name.starts_with("STEABS") {
        GroupKind::Abs
    } else {
        return Ok(None);
    };
    let Some(list) = props(&t[1..])
        .get("ATOMS")
        .map(|v| v.trim_matches(|c| c == '(' || c == ')'))
    else {
        return Ok(None);
    };
    let mut atoms = Vec::new();
    for s in list.split_whitespace().skip(1) {
        let id: usize = number(s)?;
        atoms.push(
            *ids.get(&id)
                .ok_or_else(|| fail(format!("collection names unknown atom {id}")))?,
        );
    }
    Ok(Some((kind, atoms)))
}
