//! The `ion` group (masses, isotope patterns, what a number matches, the periodic table) and `raw isotopes`, `raw companions`, `raw profile` (a pattern checked against a peak, the ions that follow it, a time course per series; kept here, not with the other `raw` rows, for the length of that table) and the `mol` group (drawn structures).

use super::Entry;

pub(crate) static TABLE: &[Entry] = &[
    Entry::new("raw isotopes", "mzlab-cli raw isotopes FILE... --mz M --rt A,B [--formula F [--adduct A]] [--set NAME=VALUE,...] [--figure PATH] [--out PATH]   M+1, M+2 vs a formula", crate::raw_iso_cmd::iso_run)
        .schema("raw-isotopes/1")
        .exits(&[0, 1, 2, 4, 5, 6]),
    Entry::new("raw companions", "mzlab-cli raw companions FILE... --mz M --rt A,B [--mz-range LO,HI] [--list PATH] [--set NAME=VALUE,...] [--out PATH]   masses rising and falling with M", crate::raw_cmd::comp::comp_run)
        .schema("raw-companions/1")
        .exits(&[0, 1, 2, 4, 5, 6]),
    Entry::new("raw profile", "mzlab-cli raw profile FILE... --mz M --rt A,B --samples PATH [--quantity area|height] [--set NAME=VALUE,...] [--figure PATH] [--dry-run] [--out PATH]   time course and shape per series", crate::raw_xic_cmd::profile::profile_run)
        .schema("raw-profile/1")
        .exits(&[0, 1, 2, 4, 5, 6]),
    Entry::new("ion mz", "mzlab-cli ion mz TEXT [--adduct A]   m/z of an ion with a signed shift", crate::plain::ion_mz_cmd::run).schema("ion_mz/1").exits(&[0, 1, 2, 6]),
    Entry::new("ion pattern", "mzlab-cli ion pattern FORMULA ADDUCT [--mass MZ] [--out PATH]   isotope pattern", crate::ion_pattern_cmd::run).schema("ion_pattern/1").exits(&[0, 1, 2, 6]),
    Entry::new("ion fit", "mzlab-cli ion fit SPEC.json|- [--set NAME=VALUE,...]   pattern vs spectrum", crate::ion_pattern_cmd::fit::run).schema("iso-fit/1").exits(&[0, 1, 2, 4]),
    Entry::new("ion formula", "mzlab-cli ion formula MZ [--json]   formulas of an m/z", crate::plain::ion_composition_cmd::run).exits(&[0, 2, 4, 6]),
    Entry::new("ms2 annotate", "mzlab-cli ms2 annotate (FORMULA --spectrum FILE|- [--adduct A] | --request REQUEST.json) [--out PATH] [--json]   formula of each MS2 peak, losses", crate::plain::ms2_annotate_cmd::run_cmd).schema("ms2-annot/1").exits(&[0, 2, 4, 6]),
    Entry::new("ms2 checks", "mzlab-cli ms2 checks (MZ --ms1 FILE|- [--window LO,HI] [--formula F]... | --request REQUEST.json) [--out PATH] [--json]   precursor purity, isotope score", crate::plain::ms2_checks_cmd::run_cmd).schema("querychecks/1").exits(&[0, 2, 4, 6]),
    Entry::new("ion match", "mzlab-cli ion match X --tables FILE.json [--set hr=1 ppm=N]   what a number may be", crate::plain::match_mz_cmd::run).schema("mz-match/1").exits(&[0, 2, 4, 6]),
    Entry::new("search", "mzlab-cli search TEXT [--table FILE] [--set NAME=VALUE...]   search box", crate::plain::search_cmd::run).schema("search/1"),
    Entry::new("ion elements", "mzlab-cli ion elements [--json]   periodic table", crate::plain::elements_cmd::run).schema("elements/1").exits(&[0, 2, 6]),
    Entry::new("mol label", "mzlab-cli mol label REQUEST.json|- [--out PATH]   formula, charge, masses", crate::mol_label_cmd::run).schema("label/1").exits(&[0, 2, 4, 6]),
    Entry::new("mol anal", "mzlab-cli mol anal REQUEST.json|-   average mass, mass %, isotopes", crate::mol_label_cmd::run_anal).schema("analysis/1").exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol check", "mzlab-cli mol check REQUEST.json|- [--out PATH]   drawing faults (valence, charge)", crate::plain::mol_check_cmd::run).schema("check/1").exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol cip", "mzlab-cli mol cip REQUEST.json|-   R/S and E/Z of a drawing", crate::plain::mol_cip_cmd::run).schema("cip/1").exits(&[0, 2, 4, 6]),
    Entry::new("mol measure", "mzlab-cli mol measure REQUEST.json|-   logP, TPSA, H-bond counts, rotors", crate::plain::mol_measure_cmd::run).schema("descriptors/1").exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol parent", "mzlab-cli mol parent SPEC [--set NAME=VALUE...]   parent card", crate::plain::mol_parent_cmd::run).schema("parent/1").exits(&[0, 1, 2, 4, 5, 6]),
    Entry::new("mol parent-ms2", "mzlab-cli mol parent-ms2 FILE [--scan N] [--card CARD]   check a card's MS2 scan", crate::plain::mol_parent_ms2_cmd::run).schema("parentms2/1").exits(&[0, 1, 2, 4, 5, 6]),
    Entry::new("mol hilite", "mzlab-cli mol hilite REQUEST.json|-   atoms an evidence colours", crate::plain::mol_hilite_cmd::run).schema("highlight/1").exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol biot", "mzlab-cli mol biot SPEC|OUT.csv   BioTransformer in, hypotheses out", crate::plain::mol_biot_cmd::run).exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol sel", "mzlab-cli mol sel REQUEST.json|-   masses, atoms, rings", crate::plain::mol_sel_cmd::run).schema("selection/1").exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol ecosar", "mzlab-cli mol ecosar STRUCTURES.csv [--read OUT.csv] [--table T.csv]   ECOSAR input, or results as columns", crate::plain::mol_ecosar_cmd::run).exits(&[0, 2, 4, 6]),
    Entry::new("mol link", "mzlab-cli mol link REQUEST.json|-   PubChem, ChEBI, BioTransformer URLs", crate::plain::mol_link_cmd::run).schema("link/1").exits(&[0, 2, 4, 6]),
    Entry::new("mol draw", "mzlab-cli mol draw SPEC [--format molfile|scene|ket|cdxml|svg|png] [--set NAME=VALUE...] [--out PATH]   molfile, KET, CDXML, picture or scene", crate::plain::mol_draw_cmd::run).exits(&[0, 1, 2, 4, 5, 6]),
    Entry::new("mol export", "mzlab-cli mol export MOLFILE|-   drawing as .mol or .sdf", crate::plain::mol_export_cmd::run).exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol open", "mzlab-cli mol open FILE|- [--check]   text the editor reads for a file", crate::plain::mol_open_cmd::run).schema("open/1").exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol cut", "mzlab-cli mol cut MOLFILE|- --set bonds=A-B[,...] [--set NAME=VALUE...]   pieces of a bond cut", crate::mol_cut_cmd::run).schema("cut/1").exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol mech", "mzlab-cli mol mech REQUEST.json|-   curved arrows well formed", crate::plain::mol_mech_cmd::run).schema("mechanism/1").exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol find", "mzlab-cli mol find QUERY [--db FILE] [--out PATH]   compound by name, formula or mass", crate::plain::mol_find_cmd::run).schema("mol-find/1").exits(&[0, 1, 2, 4, 6]),
    Entry::new("mol search", "mzlab-cli mol search --sub QUERY TARGET...   substructure search", crate::mol_search_cmd::run).exits(&[0, 1, 2, 4, 6]),
];
