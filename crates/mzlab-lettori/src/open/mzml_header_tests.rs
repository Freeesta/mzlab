//! The header of an mzML with two instrument configurations: the model, the serial number and the components come from the first one only.
#![allow(clippy::unwrap_used)]
use super::*;

const HEAD: &str = r#"<mzML><instrumentConfigurationList count="2">
<instrumentConfiguration id="IC1"><cvParam cvRef="MS" accession="MS:1000031" name="instrument model" value=""/>
<cvParam cvRef="MS" accession="MS:1000529" name="instrument serial number" value="S-1"/>
<componentList count="1"><source order="1"><cvParam cvRef="MS" accession="MS:1000073" name="electrospray ionization" value=""/></source></componentList></instrumentConfiguration>
<instrumentConfiguration id="IC2"><cvParam cvRef="MS" accession="MS:1000121" name="other model" value=""/>
<cvParam cvRef="MS" accession="MS:1000529" name="instrument serial number" value="S-2"/>
<componentList count="1"><analyzer order="1"><cvParam cvRef="MS" accession="MS:1000081" name="quadrupole" value=""/></analyzer></componentList></instrumentConfiguration>
</instrumentConfigurationList><run id="r1" startTimeStamp="2020-01-02T03:04:05Z">"#;

#[test]
fn only_the_first_instrument_configuration_makes_the_header() {
    let h = header_from(HEAD, "a.mzML", &Limits::sito()).unwrap();
    assert_eq!(
        h.instrument,
        Some(("MS:1000031".into(), "instrument model".into()))
    );
    assert_eq!(h.serial.as_deref(), Some("S-1"));
    assert_eq!(
        h.components,
        [(
            "source".to_string(),
            "MS:1000073".to_string(),
            "electrospray ionization".to_string()
        )]
    );
    assert_eq!(
        (h.run.as_str(), h.acquired.as_deref()),
        ("r1", Some("2020-01-02T03:04:05Z"))
    );
}

const SETTINGS_HEAD: &str = r#"<mzML><fileDescription><fileContent><cvParam cvRef="MS" accession="MS:1000579" name="MS1 spectrum" value=""/></fileContent>
<sourceFileList count="1"><sourceFile id="RAW1" name="a.raw" location="file:///x"/></sourceFileList>
<contact><cvParam cvRef="MS" accession="MS:1000586" name="contact name" value="Ada &amp; Co"/></contact></fileDescription>
<scanSettingsList count="1"><scanSettings id="SS1"><sourceFileRefList count="1"><sourceFileRef ref="RAW1"/></sourceFileRefList>
<targetList count="1"><target><cvParam cvRef="MS" accession="MS:1000827" name="isolation window target m/z" value="500.25"/></target></targetList></scanSettings></scanSettingsList>
<run id="r1">"#;

#[test]
fn contact_and_scan_settings_go_to_the_written_header_unchanged() {
    use mzlab_core::mzmlwrite::MzmlWriter;
    let h = header_from(SETTINGS_HEAD, "a.mzML", &Limits::sito()).unwrap();
    assert_eq!(h.opaque.contacts.len(), 1);
    let w = MzmlWriter::new(Vec::new(), &h).unwrap();
    let text = String::from_utf8(w.finish().unwrap()).unwrap();
    let contact = r#"<contact><cvParam cvRef="MS" accession="MS:1000586" name="contact name" value="Ada &amp; Co"/></contact>"#;
    assert!(text.contains(&format!("</sourceFileList>{contact}</fileDescription>")));
    let at = text.find("<scanSettingsList").unwrap();
    assert!(at > text.find("</softwareList>").unwrap());
    assert!(at < text.find("<instrumentConfigurationList").unwrap());
    // the source of the original is named as the writer names it
    assert!(text.contains(r#"<sourceFileRef ref="SRC1"/>"#));
    assert!(text.contains(r#"value="500.25""#));
}

#[test]
fn a_block_that_is_not_well_formed_or_cites_an_unknown_source_is_left_out() {
    let torn = SETTINGS_HEAD.replace("</target>", "");
    assert!(header_from(&torn, "a.mzML", &Limits::sito())
        .unwrap()
        .opaque
        .scan_settings
        .is_none());
    let other = SETTINGS_HEAD.replace(r#"ref="RAW1""#, r#"ref="NOPE""#);
    assert!(header_from(&other, "a.mzML", &Limits::sito())
        .unwrap()
        .opaque
        .scan_settings
        .is_none());
}

fn settings_of(head: &str) -> mzlab_core::mzmlwrite::opaque::Opaque {
    header_from(head, "a.mzML", &Limits::sito()).unwrap().opaque
}

#[test]
fn a_block_is_kept_only_as_well_formed_xml_the_writer_can_declare() {
    let kept = |h: &str| settings_of(h).contacts.len();
    let with = |c: &str| SETTINGS_HEAD.replace("<contact>", &format!("<contact>{c}"));
    // an attribute with a bare `&`, an unquoted one, a prefixed name and an unknown vocabulary are refused
    assert_eq!(kept(&with(r#"<userParam name="n" value="A & B"/>"#)), 0);
    assert_eq!(kept(&with(r#"<userParam name=n value="x"/>"#)), 0);
    assert_eq!(kept(&with(r#"<m:x/>"#)), 0);
    assert_eq!(
        kept(&with(r#"<cvParam cvRef="XLS" accession="X:1" name="x"/>"#)),
        0
    );
    // a group reference is an element, a word in an attribute is not
    assert_eq!(kept(&with(r#"<referenceableParamGroupRef ref="g"/>"#)), 0);
    assert_eq!(
        kept(&with(
            r#"<userParam name="n" value="referenceableParamGroupRef"/>"#
        )),
        1
    );
    // a comment, even one that names the closing tag, is no part of the block
    let c = with("<!-- </contact> -->");
    assert!(!settings_of(&c).contacts[0].contains("<!--"));
    assert_eq!(kept(&c), 1);
}

#[test]
fn source_refs_are_rewritten_whatever_their_spelling() {
    for r in [
        r#"<sourceFileRef ref='RAW1'/>"#,
        "<sourceFileRef\nref=\"RAW1\"/>",
        r#"<sourceFileRef ref="RAW1"></sourceFileRef>"#,
    ] {
        let h = SETTINGS_HEAD.replace(r#"<sourceFileRef ref="RAW1"/>"#, r);
        let t = settings_of(&h).scan_settings.unwrap();
        assert!(t.contains(r#"<sourceFileRef ref="SRC1"/>"#), "{r}: {t}");
        assert!(
            !t.contains("RAW1") && !t.contains("</sourceFileRef>"),
            "{r}: {t}"
        );
    }
}

#[test]
fn the_product_window_is_its_own_field_not_a_user_param() {
    let spectrum = br#"<spectrum id="scan=1"><cvParam cvRef="MS" accession="MS:1000511" name="ms level" value="2"/><precursorList count="1"><precursor><isolationWindow><cvParam cvRef="MS" accession="MS:1000827" name="isolation window target m/z" value="301.25"/></isolationWindow></precursor></precursorList><productList count="1"><product><isolationWindow><cvParam cvRef="MS" accession="MS:1000827" name="isolation window target m/z" value="123.5"/><cvParam cvRef="MS" accession="MS:1000828" name="isolation window lower offset" value="0.4"/></isolationWindow></product></productList><binaryDataArrayList count="0"/></spectrum>"#;
    let e = super::extra_di(spectrum);
    assert_eq!(e.product, Some(123.5));
    assert!(e.params.iter().all(|(_, v)| v != "123.5"));
    // the other terms of the product window are kept as userParams
    assert!(e.params.iter().any(|(_, v)| v == "0.4"));
    assert_eq!(super::extra_di(b"<spectrum/>").product, None);
}

#[test]
fn a_padded_product_target_is_still_read() {
    let spectrum = br#"<spectrum><productList count="1"><product><isolationWindow><cvParam cvRef="MS" accession="MS:1000827" name="isolation window target m/z" value=" 147.25 "/></isolationWindow></product></productList></spectrum>"#;
    assert_eq!(super::extra_di(spectrum).product, Some(147.25));
}

#[test]
fn a_product_target_that_is_not_finite_is_not_kept() {
    let spectrum = br#"<spectrum><productList count="1"><product><isolationWindow><cvParam cvRef="MS" accession="MS:1000827" name="isolation window target m/z" value="1e999"/></isolationWindow></product></productList></spectrum>"#;
    assert_eq!(super::extra_di(spectrum).product, None);
}

#[test]
fn a_summed_spectrum_keeps_its_combination_and_its_time_range() {
    let spectrum = br#"<spectrum id="scan=1"><cvParam cvRef="MS" accession="MS:1000511" name="ms level" value="1"/><scanList count="2"><cvParam cvRef="MS" accession="MS:1000571" name="sum of spectra"/><scan><cvParam cvRef="MS" accession="MS:1000016" name="scan start time" value="60" unitName="second"/></scan><scan><cvParam cvRef="MS" accession="MS:1000016" name="scan start time" value="1.5" unitName="minute"/></scan></scanList><binaryDataArrayList count="0"/></spectrum>"#;
    let e = super::extra_di(spectrum);
    assert_eq!((e.combination, e.rt_end), (Some(571), Some(1.5)));
    assert!(e.params.is_empty(), "{:?}", e.params);
    // one scan, or no combination term: nothing to keep
    let one = br#"<spectrum><scanList count="1"><cvParam cvRef="MS" accession="MS:1000795" name="no combination"/><scan><cvParam cvRef="MS" accession="MS:1000016" name="scan start time" value="1" unitName="minute"/></scan></scanList></spectrum>"#;
    let e = super::extra_di(one);
    assert_eq!((e.combination, e.rt_end), (None, None));
}

#[test]
fn the_end_of_a_combined_spectrum_is_the_last_scans_own_time() {
    let scan = |t: &str| {
        format!(
            r#"<scan><cvParam cvRef="MS" accession="MS:1000016" name="scan start time" value="{t}" unitCvRef="UO" unitAccession="UO:0000010" unitName=""/></scan>"#
        )
    };
    let wrap = |body: String| {
        format!(
            r#"<spectrum id="s"><scanList count="9"><cvParam cvRef="MS" accession="MS:1000575" name="mean of spectra"/>{body}</scanList></spectrum>"#
        )
    };
    // the unit by its accession alone: seconds
    let e = super::extra_di(wrap(scan("60") + &scan("120")).as_bytes());
    assert_eq!((e.combination, e.rt_end), (Some(575), Some(2.0)));
    // more scans than the parameter list keeps: still the last one
    let many: String = (1..=80).map(|k| scan(&(k * 60).to_string())).collect();
    assert_eq!(super::extra_di(wrap(many).as_bytes()).rt_end, Some(80.0));
    // a last scan without a time gives no end, never an earlier scan's time
    let open = r#"<scan><cvParam cvRef="MS" accession="MS:1000512" name="filter string" value="x"/></scan>"#;
    let e = super::extra_di(wrap(scan("60") + &scan("120") + open).as_bytes());
    assert_eq!(e.rt_end, None);
}
