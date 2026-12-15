//! An mzML with a FAIMS compensation voltage on each scan (MS:1001581, no filter string) opens as one channel per voltage: named by it, with its own
//! XIC. Synthetic data.
#![allow(clippy::unwrap_used)]

use base64::Engine;
use mzlab_core::channels::Channels;
use mzlab_core::idxread::Index;
use mzlab_core::iteminfo::Facts;
use mzlab_core::mzidx::build_mzml_to_vec;
use mzlab_core::routes::{Query, Routes};
use mzlab_core::upload::prepare;

fn b64(v: &[f64]) -> String {
    base64::engine::general_purpose::STANDARD
        .encode(v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

/// 40 MS1 scans alternating between two voltages; the ion at 200.2 is seen at -45 V only, the one at 300.2 at -60 V only.
fn file(cv: [&str; 2]) -> Vec<u8> {
    let mut s =
        String::from("<?xml version=\"1.0\"?><mzML><run id=\"r\"><spectrumList count=\"40\">\n");
    for i in 0..40usize {
        let k = i % 2;
        let (mz, y) = if k == 0 {
            (200.2, 1000.0)
        } else {
            (300.2, 500.0)
        };
        s += &format!(
            "<spectrum index=\"{i}\" id=\"scan={i}\" defaultArrayLength=\"1\"><cvParam cvRef=\"MS\" accession=\"MS:1000511\" name=\"ms level\" value=\"1\"/>\
             <cvParam cvRef=\"MS\" accession=\"MS:1000130\" name=\"positive scan\"/><cvParam cvRef=\"MS\" accession=\"MS:1000127\" name=\"centroid spectrum\"/>\
             <scanList count=\"1\"><scan><cvParam cvRef=\"MS\" accession=\"MS:1000016\" name=\"scan start time\" value=\"{}\" unitName=\"minute\"/>\
             <cvParam cvRef=\"MS\" accession=\"MS:1001581\" name=\"FAIMS compensation voltage\" value=\"{}\"/></scan></scanList>\
             <binaryDataArrayList count=\"2\">\
             <binaryDataArray encodedLength=\"1\"><cvParam accession=\"MS:1000523\" name=\"64-bit float\"/><cvParam accession=\"MS:1000576\" name=\"no compression\"/><cvParam accession=\"MS:1000514\" name=\"m/z array\"/><binary>{}</binary></binaryDataArray>\
             <binaryDataArray encodedLength=\"1\"><cvParam accession=\"MS:1000523\" name=\"64-bit float\"/><cvParam accession=\"MS:1000576\" name=\"no compression\"/><cvParam accession=\"MS:1000515\" name=\"intensity array\"/><binary>{}</binary></binaryDataArray>\
             </binaryDataArrayList></spectrum>\n",
            i as f64 * 0.01,
            cv[k],
            b64(&[mz]),
            b64(&[y])
        );
    }
    s += "</spectrumList></run></mzML>\n";
    s.into_bytes()
}

fn index(cv: [&str; 2]) -> Index<Vec<u8>> {
    let mut b = file(cv);
    let n = b.len() as u64;
    let p = prepare(&mut b, n, "faims.mzML").unwrap();
    let idx = build_mzml_to_vec(&p.table, &b, 64 << 20).unwrap().0;
    let m = idx.len() as u64;
    Index::open(idx, m).unwrap()
}

#[test]
fn each_voltage_is_a_channel_named_by_it() {
    let idx = index(["-45.00", "-60.00"]);
    let c = Channels::da(&idx.scans, &[], &Facts::default(), "faims.mzML");
    let ms: Vec<(&str, &str, u32)> =
        c.v.iter()
            .filter(|x| x.id.starts_with("ms:"))
            .map(|x| (x.id.as_str(), x.label.as_str(), x.n))
            .collect();
    assert_eq!(ms.len(), 2, "{ms:?}");
    assert!(ms.iter().all(|m| m.2 == 20));
    assert!(
        ms.iter()
            .any(|m| m.0.contains("cv=-45.00") && m.1.ends_with("CV -45.00")),
        "{ms:?}"
    );
    assert!(
        ms.iter()
            .any(|m| m.0.contains("cv=-60.00") && m.1.ends_with("CV -60.00")),
        "{ms:?}"
    );
}

#[test]
fn a_file_with_one_voltage_keeps_one_channel() {
    let idx = index(["-45.00", "-45.00"]);
    let c = Channels::da(&idx.scans, &[], &Facts::default(), "faims.mzML");
    assert_eq!(c.v.iter().filter(|x| x.id.starts_with("ms:")).count(), 1);
}

#[test]
fn the_xic_of_a_channel_sees_only_its_voltage() {
    let mut r = Routes::new(index(["-45.00", "-60.00"]));
    let list = r
        .handle("/api/channels", &Query::parse(""))
        .unwrap()
        .unwrap();
    let id_of = |cv: &str| -> String {
        let at = list.find(&format!("ms:cv={cv}")).unwrap();
        list[at..].split('"').next().unwrap().to_string()
    };
    let y_sum = |j: &str| -> f64 {
        let at = j.find("\"y\":[").unwrap() + 5;
        j[at..]
            .split(']')
            .next()
            .unwrap()
            .split(',')
            .filter_map(|v| v.parse::<f64>().ok())
            .sum()
    };
    for (cv, mz, seen) in [
        ("-45.00", "200.2", 20000.0),
        ("-45.00", "300.2", 0.0),
        ("-60.00", "300.2", 10000.0),
        ("-60.00", "200.2", 0.0),
    ] {
        let q = format!("mz={mz}&tol=0.1&smooth=3&channel={}", id_of(cv));
        let j = r.handle("/api/xic", &Query::parse(&q)).unwrap().unwrap();
        assert!((y_sum(&j) - seen).abs() < 1.0, "{cv} {mz}: {j}");
    }
}
