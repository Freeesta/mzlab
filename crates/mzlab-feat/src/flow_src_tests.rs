use super::*;

fn text() -> String {
    let spectrum = |i: usize| {
        format!(
            "<spectrum index=\"{i}\" id=\"scan={i}\"><precursorList><precursor><isolationWindow>\
             <cvParam cvRef=\"MS\" accession=\"MS:1000827\" value=\"{}\"/><cvParam cvRef=\"MS\" accession=\"MS:1000828\" value=\"1.5\"/>\
             <cvParam cvRef=\"MS\" accession=\"MS:1000829\" value=\"2.5\"/></isolationWindow><selectedIon>\
             <cvParam cvRef=\"MS\" accession=\"MS:1000041\" value=\"{}\"/><cvParam cvRef=\"MS\" accession=\"MS:1000042\" value=\"{}.5\"/>\
             </selectedIon></precursor></precursorList><binary>AAAA</binary></spectrum>\n",
            200 + i,
            1 + i % 3,
            1000 * i
        )
    };
    let body: String = (0..9).map(spectrum).collect();
    format!("<mzML><run><spectrumList count=\"9\">\n{body}</spectrumList><chromatogramList/></run></mzML>")
}

fn same(a: &[Extra], b: &[Extra]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(x, y)| {
            (x.charge, x.width, x.iso, x.prec_int) == (y.charge, y.width, y.iso, y.prec_int)
        })
}

#[test]
fn the_blocks_give_the_extras_of_the_whole_text_whatever_their_size() {
    let t = text();
    let whole = extras(&t);
    assert_eq!(whole.len(), 9);
    assert_eq!(whole[2].charge, Some(3));
    for size in [1, 2, 9, 10, 11, 64, 300, t.len()] {
        let mut sp = Splitter::default();
        t.as_bytes().chunks(size).for_each(|c| sp.feed(c));
        assert!(same(&sp.done(), &whole), "block of {size} bytes");
    }
    assert!(same(&Splitter::default().done(), &[]));
}

#[test]
fn bytes_and_blocks_give_the_same_extras_and_run() {
    let t = text().into_bytes();
    let mut v = t.clone();
    let (a, b) = (
        Data::Bytes(&t).extras().unwrap(),
        Data::Blocks(&mut v, t.len() as u64).extras().unwrap(),
    );
    assert!(same(&a, &b));
}
