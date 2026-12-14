//! The signature of the web-part manifest (SEC-WEB-MANIFEST-SIGN): `pages.yml` signs `static/manifest.json` with the updater key
//! (`cargo tauri signer sign`, minisign) into `static/manifest.json.sig`; the app checks it against the updater public key compiled in
//! before it trusts any hash of the manifest. The files themselves are then checked by those hashes (`update.rs`), so one signature covers them.
//! A binary built without the key (no `pubkey` in its configuration) checks nothing, as its self-updater does not exist either.

use std::sync::OnceLock;

use base64::Engine;
use minisign_verify::{PublicKey, Signature};

use super::{parse_manifest, Manifest, Source, UpdateError, MANIFEST};

/// The signature beside the manifest on the site.
pub const SIG: &str = "static/manifest.json.sig";
/// A minisign signature in base64 is under 500 bytes: a longer answer is not one.
const SIG_MAX: u64 = 4096;

static PUBKEY: OnceLock<Option<String>> = OnceLock::new();

/// At start, from the updater configuration: the base64 public key, or None (no key compiled in). Set once; later calls change nothing.
pub fn set_pubkey(key: Option<&str>) {
    let _ = PUBKEY.set(
        key.map(str::trim)
            .filter(|k| !k.is_empty())
            .map(String::from),
    );
}

fn pubkey() -> Option<&'static str> {
    PUBKEY.get().and_then(|k| k.as_deref())
}

fn unb64(s: &[u8]) -> Option<String> {
    let t: Vec<u8> = s
        .iter()
        .copied()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    let raw = base64::engine::general_purpose::STANDARD.decode(t).ok()?;
    String::from_utf8(raw).ok()
}

/// `true` when `sig` (the `.sig` file, base64 of a minisign signature) signs `data` with `key` (base64 of a minisign public key file).
pub fn verify(data: &[u8], sig: &[u8], key: &str) -> bool {
    let (Some(k), Some(s)) = (unb64(key.as_bytes()), unb64(sig)) else {
        return false;
    };
    match (PublicKey::decode(&k), Signature::decode(&s)) {
        (Ok(k), Ok(s)) => k.verify(data, &s, true).is_ok(),
        _ => false,
    }
}

/// The manifest of `src`, its signature checked with `key` (None: not checked). A mismatch asks the signature once more with a cache
/// buster (a CDN may hold the old `.sig` for a moment after a deploy), then is `update.error.signature`.
pub fn fetch_with(src: &dyn Source, key: Option<&str>) -> Result<Manifest, UpdateError> {
    let data = src.get(MANIFEST)?;
    if let Some(key) = key {
        let buster = super::sha256_hex(&data);
        let ok = src
            .get_capped(SIG, None, SIG_MAX)
            .is_ok_and(|s| verify(&data, &s, key))
            || (src.retry_differs(&buster[..16])
                && src
                    .get_capped(SIG, Some(&buster[..16]), SIG_MAX)
                    .is_ok_and(|s| verify(&data, &s, key)));
        if !ok {
            return Err(UpdateError::new("update.error.signature", SIG));
        }
    }
    parse_manifest(&data)
}

/// `fetch_with` and the key of this binary.
pub fn fetch(src: &dyn Source) -> Result<Manifest, UpdateError> {
    fetch_with(src, pubkey())
}

#[cfg(test)]
#[path = "update_sign_tests.rs"]
mod tests;
