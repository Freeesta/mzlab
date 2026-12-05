//! A stored `parent/1` as the source of a new card (request key `card`): the ion, the retention time or the reference MS2 change, the structure
//! stays. The structure is read again from the card's SMILES (the only structure a card holds); what the card says of its source (`input`,
//! the name, the notes of the drawing such as `molfile_version` and the warning `records`) is carried over, because the source itself (a
//! molfile) is not in the card. The predicted pKa groups keep the order and atom numbers of the source when the SMILES gives the same groups.

use mzlab_core::error::{Error, Result};
use mzlab_core::json::{round, Value};

use super::super::protomer::Group;

/// The notes the card builder writes itself; every other note of a stored card came from its source and is kept.
const OWN_CHOICES: [&str; 4] = ["adduct", "adducts", "isotopes", "predicted"];
const OWN_WARNINGS: [&str; 4] = ["smiles", "charged", "pka", "card"];

/// Notes carried over from a stored card: key and value, as stored.
pub(super) type Pairs<'a> = Vec<(&'a str, &'a str)>;

/// A stored card, checked: what the new card takes from it.
pub(super) struct Kept<'a> {
    pub card: &'a Value,
    pub smiles: &'a str,
    pub kind: &'a str,
    pub spec: &'a str,
    pub name: &'a str,
}

fn bad(why: &str) -> Error {
    Error::new("err.parent.request").with("why", why)
}

fn is_note(n: &Value) -> bool {
    n.get("key").and_then(Value::str).is_some() && n.get("value").and_then(Value::str).is_some()
}

/// The `card` of the request, if any. It replaces `spec` (and `db`): both together are refused, as is a card that is no `parent/1` with a SMILES.
pub(super) fn kept_of(v: &Value) -> Result<Option<Kept<'_>>> {
    let Some(card) = v.get("card").filter(|c| !c.is_null()) else {
        return Ok(None);
    };
    if v.get("spec").is_some() || v.get("db").is_some() {
        return Err(bad("card: it takes the place of spec and db"));
    }
    if card.get("schema").and_then(Value::str) != Some("parent/1") {
        return Err(bad("card: schema is parent/1"));
    }
    let s = |k: &str| card.get(k).and_then(Value::str);
    let smiles = s("smiles")
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| bad("card: it has no SMILES to read the structure from"))?;
    let input = card.get("input");
    let field = |k: &str| input.and_then(|i| i.get(k)).and_then(Value::str);
    let (Some(kind), Some(spec)) = (field("kind"), field("spec")) else {
        return Err(bad("card: input has kind and spec"));
    };
    let notes_ok = ["choices", "warnings"].iter().all(|k| {
        card.get(k)
            .is_none_or(|l| matches!(l, Value::Arr(a) if a.iter().all(is_note)))
    });
    if !notes_ok {
        return Err(bad("card: choices and warnings are lists of {key, value}"));
    }
    Ok(Some(Kept {
        card,
        smiles,
        kind,
        spec,
        name: s("name").unwrap_or("").trim(),
    }))
}

impl Kept<'_> {
    /// The source notes of the stored card, in their order: every choice or warning that the card builder does not write itself.
    pub fn notes(&self) -> (Pairs<'_>, Pairs<'_>) {
        (
            self.take("choices", &OWN_CHOICES),
            self.take("warnings", &OWN_WARNINGS),
        )
    }

    fn take(&self, key: &str, own: &[&str]) -> Vec<(&str, &str)> {
        let list = self.card.get(key).map_or(&[][..], Value::arr);
        list.iter()
            .filter_map(|n| Some((n.get("key")?.str()?, n.get("value")?.str()?)))
            .filter(|(k, _)| !own.contains(k))
            .collect()
    }

    /// The groups made now in the order of the stored card, each with the stored atom number: `None` unless every stored group (name, kind,
    /// pKa) is one made now, each once.
    pub fn atoms(&self, made: &[Group]) -> Option<Vec<(usize, usize)>> {
        let pka = self.card.get("predicted")?.get("pka")?;
        let stored = pka.get("groups")?.arr();
        let mut used = vec![false; made.len()];
        let mut order = Vec::with_capacity(stored.len());
        for s in stored {
            let atom = s
                .get("atom")?
                .f64()
                .filter(|a| a.fract() == 0.0 && *a >= 0.0)?;
            let i = (0..made.len()).find(|&i| {
                let x = &made[i];
                !used[i]
                    && s.get("group").and_then(Value::str) == Some(x.group)
                    && s.get("kind").and_then(Value::str)
                        == Some(if x.acid { "acid" } else { "base" })
                    && s.get("pka").and_then(Value::f64) == Some(round(x.pka, 2))
            })?;
            used[i] = true;
            order.push((i, atom as usize));
        }
        (order.len() == made.len()).then_some(order)
    }
}
