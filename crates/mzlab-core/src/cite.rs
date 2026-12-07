//! The citation of mzLab, written ONCE for every output that carries it: the CLI (`mzlab-cli` `citation.rs` re-exports it) and the pages the engine renders on the
//! site, in the app and from the CLI (the feature card), so the three print the same line. When the DOI exists, set `DOI` here and in `CITATION.cff`.

/// The repository the software is cited by.
pub const URL: &str = "https://github.com/Freeesta/mzlab";
/// The DOI, once there is one (never invent it): `Some("10.xxxx/...")`.
pub const DOI: Option<&str> = None;
/// The ORCID iD of the author (the site shows it as a link in the info window; `CITATION.cff` carries the same one).
pub const ORCID: &str = "0009-0008-0718-6561";
/// The version of this build (the workspace version, the same in every crate).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// `mzLab 1.2.3, https://github.com/Freeesta/mzlab, DOI: to be added`.
pub fn text() -> String {
    format!(
        "mzLab {VERSION}, {URL}, DOI: {}",
        DOI.unwrap_or("to be added")
    )
}
