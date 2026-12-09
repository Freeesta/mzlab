//! `mzlab-cli mol mech REQUEST.json|- [--out PATH]`: the `mechanism/1` check of the curved arrows of a mechanism drawn on a structure (each arrow starts at
//! a lone pair, a bond or a radical and ends at an atom or a bond; drawn lone pairs fit the atom), byte for byte what the Draw page and the app show.

use crate::Outcome;

pub const HELP: &str = "mzlab-cli mol mech: whether the curved arrows of a mechanism are well formed, as JSON (mechanism/1). Form only: it never says
which mechanism is right.

usage: mzlab-cli mol mech REQUEST.json|- [--out PATH]

  REQUEST.json  {\"molfile\": V2000 or V3000 text, \"arrows\": [{\"kind\": \"pair\"|\"single\", \"from\": {\"lone\"|\"radical\": ATOM} or {\"bond\": [A, B]},
                \"to\": {\"atom\": ATOM} or {\"bond\": [A, B]}}, ...], \"lone\": [[ATOM, PAIRS], ...]}: atoms are 0-based positions of the
                molfile; pair = full head (two electrons), single = half head (one); - reads the standard input
  --out PATH    write there instead of the standard output

The answer is {\"schema\": \"mechanism/1\", \"arrows\": [{kind, from, to, electrons, ok, problem?}], \"lone\": [{atom, pairs, max?, ok}],
\"ok\"}; problem is noLonePair, noRadical, pairFromRadical, noBond or same.";

pub fn run(args: Vec<String>) -> Outcome {
    crate::emit::request(args, HELP, "mol mech", |text| {
        mzlab_feat::chem::mech::mech_json(text).map_err(|e| Outcome::fail(&e.to_string()))
    })
}

#[cfg(test)]
#[path = "mol_mech_tests.rs"]
mod tests;
