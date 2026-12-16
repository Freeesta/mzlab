//! Fields of the GNPS and MSnLib MGF files: an InChI without a key gives the first block, the GNPS instrument and adduct are kept.
use mzlab_lib::parse::{parse_all, Format};

const GNPS: &str = "BEGIN IONS
PEPMASS=195.0877
CHARGE=1
MSLEVEL=2
SOURCE_INSTRUMENT=LC-ESI-qTof
IONMODE=Positive
NAME=Caffeine M+H
SMILES=Cn1cnc2c1c(=O)n(C)c(=O)n2C
INCHI=InChI=1S/C8H10N4O2/c1-10-4-9-6-5(10)7(13)12(3)8(14)11(6)2/h4H,1-3H3
INCHIAUX=N/A
SPECTRUMID=CCMSLIB00000000001
110.07 12
138.07 100
END IONS
BEGIN IONS
PEPMASS=195.0877
IONMODE=Positive
NAME=Unknown compound
INCHI=N/A
INCHIAUX=N/A
110.07 12
END IONS
BEGIN IONS
PEPMASS=195.0877
IONMODE=Positive
NAME=Caffeine [M+H]+
ADDUCT=[M+Na]+
INCHIKEY=RYYVLZVUVIJVGH-UHFFFAOYSA-N
INCHI=InChI=1S/C8H10N4O2/c1-10-4-9-6-5(10)7(13)12(3)8(14)11(6)2/h4H,1-3H3
110.07 12
END IONS
";

#[test]
fn an_inchi_alone_gives_the_first_block_and_the_gnps_fields_are_kept() {
    let (out, st) = parse_all(Format::Mgf, GNPS.as_bytes());
    assert_eq!(st.read, 3);
    let m = &out[0].meta;
    assert_eq!(m.inchikey, "RYYVLZVUVIJVGH");
    assert_eq!(
        (m.instrument.as_str(), m.adduct.as_str()),
        ("LC-ESI-qTof", "M+H")
    );
    assert_eq!(m.accession, "CCMSLIB00000000001");
    // no InChI, no key; a name that does not end in an adduct keeps the adduct empty
    assert_eq!(
        (out[1].meta.inchikey.as_str(), out[1].meta.adduct.as_str()),
        ("", "")
    );
    // a key and an adduct given by the record win over the InChI and the name
    assert_eq!(out[2].meta.inchikey, "RYYVLZVUVIJVGH-UHFFFAOYSA-N");
    assert_eq!(out[2].meta.adduct, "[M+Na]+");
}

#[test]
fn a_word_that_only_looks_like_an_adduct_is_not_one() {
    for (name, adduct) in [
        ("Compound M", ""),
        ("M+H", ""),
        ("Vitamin M-3", ""),
        ("Caffeine M+2H", "M+2H"),
        ("alpha [M+H]+", "[M+H]+"),
        ("Mono-ethyl phthalate", ""),
    ] {
        let t = format!("BEGIN IONS\nPEPMASS=100\nNAME={name}\n50 10\nEND IONS\n");
        let (out, _) = parse_all(Format::Mgf, t.as_bytes());
        assert_eq!(out[0].meta.adduct, adduct, "{name}");
    }
}

#[test]
fn an_adduct_in_the_name_sets_the_polarity_and_a_placeholder_key_gives_way_to_the_inchi() {
    let mgf = "BEGIN IONS
PEPMASS=195.0877
NAME=Caffeine [M-H]-
INCHIKEY=N/A
INCHI=InChI=1S/C8H10N4O2/c1-10-4-9-6-5(10)7(13)12(3)8(14)11(6)2/h4H,1-3H3
110.07 12
END IONS
BEGIN IONS
PEPMASS=195.0877
NAME=Caffeine [M-H]-
ADDUCT=[M+H]+
IONMODE=Negative
INCHIKEY=NA
110.07 12
END IONS
";
    let (out, st) = parse_all(Format::Mgf, mgf.as_bytes());
    assert_eq!(st.read, 2);
    // no mode or charge field: the adduct at the end of the name decides, like an explicit ADDUCT line would
    assert_eq!((out[0].pol, out[0].meta.adduct.as_str()), (-1, "[M-H]-"));
    assert_eq!(out[0].meta.inchikey, "RYYVLZVUVIJVGH");
    // an explicit mode wins over the adduct; a placeholder key with no InChI stays empty
    assert_eq!(out[1].pol, -1);
    assert_eq!(out[1].meta.inchikey, "");
}
