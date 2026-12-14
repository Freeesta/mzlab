//! Tests of `update_sign.rs`: a minisign key pair and signatures made once for these tests (prehashed, as `cargo tauri signer sign` makes them).

use std::collections::BTreeMap;
use std::sync::Mutex;

use super::*;

const DATA: &[u8] = br#"{"version":"abc","desktop_min":"1.0.0","files":{}}"#;
const KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXkKUldRQkFnTUVCUVlIQ09mZzdkS1BZdGV4U3BHSFhmOVZ3OEtlN0IxaDlOZkpHSGZBaVBSS2VVbGQK";
const GOOD: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRQkFnTUVCUVlIQ0FLWWdFTTZwcjNpdkVSMm5zdFhhajJWUkZpSkZyUWJRbGhpQ0NGUHlHTU40L2lHTld3eDcrNHVPcHFudjdNditwM25kazBpQzR4eDBCdzRIRENvZEFnPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzY1NzAwMDAwCWZpbGU6bWFuaWZlc3QuanNvbgpuUjduTHJra0I1dlFvbHBIdnVBNncxQ09uNUlYdVh4UkZnV3g0aWFQZTR4MkJiN1BBcjY5bm5mekE1ek1VVTNjcExSRHlrVWZ2UUtKeVNHU3Z3U1VEdz09Cg==";
const OTHER_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXkKUldRTERBME9EeEFSRXVLZHhMbFRTVU1zL2dsRzJta0o4eDdyRUVJcEFoSkNFaXZ2TDhoZUxsaVUK";
const OTHER: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRTERBME9EeEFSRXBzM1FzTGZrdGx6cXBqZEd6MFUyR3hzeHF5Q2E4T3NtbWthbkJXVFVranNsejgzTDBJOU5vSW1kcWhsK2ljbU5SNW5NcldZVVY2b2dEMkJDc2NLU0FZPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzY1NzAwMDAwCWZpbGU6bWFuaWZlc3QuanNvbgpPZjE3YWJkRkQ4QWZXZUdNbkFLcjNxbXkxa3k2aVpvNUx4WkJ1SFhSMHlzU3hrSGJHMFpNU0ZwRzBJZUJ6N3ZoeVUvMWlxT1dNRjM1UG80MHVOM0xDdz09Cg==";

/// A site in memory; `stale` answers the plain `.sig` with an old one and the cache-busted one with the right one (a CDN after a deploy).
struct Site {
    files: BTreeMap<String, Vec<u8>>,
    stale: Option<Vec<u8>>,
    asked: Mutex<Vec<String>>,
}
impl Source for Site {
    fn get(&self, rel: &str) -> Result<Vec<u8>, UpdateError> {
        self.asked.lock().unwrap().push(rel.to_string());
        match (&self.stale, rel == SIG) {
            (Some(old), true) => Ok(old.clone()),
            _ => self
                .files
                .get(rel)
                .cloned()
                .ok_or_else(|| UpdateError::new("update.error.http", "404")),
        }
    }
    fn get_versioned(&self, rel: &str, v: &str) -> Result<Vec<u8>, UpdateError> {
        self.asked.lock().unwrap().push(format!("{rel}?{v}"));
        self.files
            .get(rel)
            .cloned()
            .ok_or_else(|| UpdateError::new("update.error.http", "404"))
    }
    fn retry_differs(&self, _v: &str) -> bool {
        true
    }
}
fn site(data: &[u8], sig: Option<&str>) -> Site {
    let mut files = BTreeMap::from([(MANIFEST.to_string(), data.to_vec())]);
    if let Some(s) = sig {
        files.insert(SIG.to_string(), s.as_bytes().to_vec());
    }
    Site {
        files,
        stale: None,
        asked: Mutex::new(vec![]),
    }
}

#[test]
fn a_signed_manifest_passes_and_parses() {
    assert!(verify(DATA, GOOD.as_bytes(), KEY));
    let m = fetch_with(&site(DATA, Some(GOOD)), Some(KEY)).unwrap();
    assert_eq!(m.version, "abc");
}

#[test]
fn a_changed_byte_another_key_or_no_signature_is_refused() {
    let mut bad = DATA.to_vec();
    bad[12] ^= 1;
    assert!(!verify(&bad, GOOD.as_bytes(), KEY));
    assert!(!verify(DATA, OTHER.as_bytes(), KEY));
    assert!(!verify(DATA, GOOD.as_bytes(), OTHER_KEY));
    assert!(!verify(DATA, b"not base64 !", KEY));
    for s in [
        site(&bad, Some(GOOD)),
        site(DATA, Some(OTHER)),
        site(DATA, None),
    ] {
        let e = fetch_with(&s, Some(KEY)).unwrap_err();
        assert_eq!(e.key, "update.error.signature");
    }
}

#[test]
fn without_a_key_nothing_is_checked_or_asked() {
    let s = site(DATA, None);
    assert_eq!(fetch_with(&s, None).unwrap().version, "abc");
    assert_eq!(*s.asked.lock().unwrap(), vec![MANIFEST.to_string()]);
}

#[test]
fn a_stale_signature_is_asked_once_more_with_a_cache_buster() {
    let mut s = site(DATA, Some(GOOD));
    s.stale = Some(OTHER.as_bytes().to_vec());
    assert_eq!(fetch_with(&s, Some(KEY)).unwrap().version, "abc");
    let asked = s.asked.lock().unwrap();
    assert_eq!(asked.len(), 3);
    assert!(asked[2].starts_with(&format!("{SIG}?")));
}

#[test]
fn whitespace_around_the_base64_is_ignored() {
    assert!(verify(DATA, format!("{GOOD}\n").as_bytes(), KEY));
}

/// Made by `cargo tauri signer generate` and `cargo tauri signer sign` 2.12.3 (the CLI and version of the workflows): the format they write.
#[test]
fn the_output_of_the_tauri_signer_passes() {
    let data = br#"{"version":"x","desktop_min":"1.0.0","files":{}}"#;
    let key = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEE3RkU4NjVCMEVEQ0I5NkEKUldScXVkd09XNGIrcDVJY0diUkR2L3hLZWFEd1BUdFRYQURxMis5WVRwNnNnRjZ2SGVHUUp4QXQK";
    let sig = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVScXVkd09XNGIrcDUzZzhESHJ4dVFhS1UzYTQyeVkxNStZY3J6NHV6UXVBc3dLQTljWmtFYWgvVG1Id0xTVkV1YzU4dlV6WEt1eDJRbE81aDhPTEVGQ2hscTkzZGt3UXdVPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3MjU3NTE4CWZpbGU6bWFuaWZlc3QuanNvbgphbmIwa1NRRnN2Z29tbUNEOW96TUMyd2Q5TC9qWnVOYklSTzIvem9lSENkRFdrckpyMEE5TFRzeERudG5vdkFPY3F0N3VCckxSWW1GZmI3N0tIenpCZz09Cg==";
    assert!(verify(data, sig.as_bytes(), key));
    assert!(!verify(&data[1..], sig.as_bytes(), key));
}
