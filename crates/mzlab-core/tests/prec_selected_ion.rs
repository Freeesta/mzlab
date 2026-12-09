//! `Scan::prec` is the selected ion when the file states one, else the window centre. Synthetic mzML with an asymmetric window and with a
//! selected ion that is not the target.

use mzlab_core::idxread::Index;
use mzlab_core::mzidx::build_mzml_to_vec;
use mzlab_core::upload::prepare;

fn b64(vals: &[f64]) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = vals.iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut s = String::new();
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

/// One MS2 spectrum: target, lower and upper offset of the window, and the selected ion (`None`: not written).
fn ms2(i: usize, target: f64, lo: f64, hi: f64, sel: Option<f64>) -> String {
    let selected = sel.map_or(String::new(), |s| {
        format!("<selectedIonList count=\"1\"><selectedIon><cvParam cvRef=\"MS\" accession=\"MS:1000744\" name=\"selected ion m/z\" value=\"{s}\"/></selectedIon></selectedIonList>")
    });
    format!(
        "<spectrum index=\"{i}\" id=\"scan={}\" defaultArrayLength=\"2\"><cvParam cvRef=\"MS\" accession=\"MS:1000511\" name=\"ms level\" value=\"2\"/><cvParam cvRef=\"MS\" accession=\"MS:1000130\" name=\"positive scan\"/><cvParam cvRef=\"MS\" accession=\"MS:1000127\" name=\"centroid spectrum\"/><scanList count=\"1\"><scan><cvParam cvRef=\"MS\" accession=\"MS:1000016\" name=\"scan start time\" value=\"1\" unitCvRef=\"UO\" unitAccession=\"UO:0000031\" unitName=\"minute\"/></scan></scanList><precursorList count=\"1\"><precursor><isolationWindow><cvParam cvRef=\"MS\" accession=\"MS:1000827\" name=\"isolation window target m/z\" value=\"{target}\"/><cvParam cvRef=\"MS\" accession=\"MS:1000828\" name=\"isolation window lower offset\" value=\"{lo}\"/><cvParam cvRef=\"MS\" accession=\"MS:1000829\" name=\"isolation window upper offset\" value=\"{hi}\"/></isolationWindow>{selected}</precursor></precursorList><binaryDataArrayList count=\"2\"><binaryDataArray encodedLength=\"24\"><cvParam cvRef=\"MS\" accession=\"MS:1000523\" name=\"64-bit float\"/><cvParam cvRef=\"MS\" accession=\"MS:1000576\" name=\"no compression\"/><cvParam cvRef=\"MS\" accession=\"MS:1000514\" name=\"m/z array\"/><binary>{}</binary></binaryDataArray><binaryDataArray encodedLength=\"24\"><cvParam cvRef=\"MS\" accession=\"MS:1000523\" name=\"64-bit float\"/><cvParam cvRef=\"MS\" accession=\"MS:1000576\" name=\"no compression\"/><cvParam cvRef=\"MS\" accession=\"MS:1000515\" name=\"intensity array\"/><binary>{}</binary></binaryDataArray></binaryDataArrayList></spectrum>",
        i + 1,
        b64(&[100.0, 200.0]),
        b64(&[10.0, 20.0])
    )
}

fn scans_of(spectra: &[String]) -> Vec<f64> {
    let bytes = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<mzML xmlns=\"http://psi.hupo.org/ms/mzml\" version=\"1.1.0\"><cvList count=\"1\"><cv id=\"MS\" fullName=\"PSI-MS\" version=\"4.1.0\" URI=\"x\"/></cvList><run id=\"r\"><spectrumList count=\"{}\" defaultDataProcessingRef=\"d\">{}</spectrumList></run></mzML>",
        spectra.len(),
        spectra.concat()
    )
    .into_bytes();
    let mut src = bytes.clone();
    let p = prepare(&mut src, bytes.len() as u64, "t.mzML").unwrap();
    let (idx, _) = build_mzml_to_vec(&p.table, &bytes, 64 << 20).unwrap();
    let len = idx.len() as u64;
    let ix = Index::open(idx, len).unwrap();
    ix.scans.iter().map(|s| s.prec(-1.0)).collect()
}

#[test]
fn selected_ion_wins_over_the_window_centre() {
    let got = scans_of(&[
        // asymmetric window 300.1-301.6: centre 300.85, selected ion 300.4
        ms2(0, 300.5, 0.4, 1.1, Some(300.4)),
        // selected ion differs from the target
        ms2(1, 450.0, 0.5, 0.5, Some(450.2)),
        // no selected ion: the target, not the centre of the asymmetric window (500.5)
        ms2(2, 500.0, 0.4, 1.4, None),
    ]);
    assert!((got[0] - 300.4).abs() < 1e-9, "{got:?}");
    assert!((got[1] - 450.2).abs() < 1e-9, "{got:?}");
    assert!((got[2] - 500.0).abs() < 1e-9, "{got:?}");
}
