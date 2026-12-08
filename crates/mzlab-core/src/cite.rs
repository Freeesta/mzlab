//! The citation of mzLab, written ONCE for every output that carries it: the CLI (`mzlab-cli` `citation.rs` re-exports it) and the pages the engine renders on the
//! site, in the app and from the CLI (the feature card), so the three print the same line. `DOI` here and `doi` in `CITATION.cff` are the same concept DOI.

/// The repository the software is cited by.
pub const URL: &str = "https://github.com/Freeesta/mzlab";
/// The concept DOI on Zenodo: it always resolves to the newest release (never invent a DOI).
pub const DOI: Option<&str> = Some("10.5281/zenodo.24946752");
/// The ORCID iD of the author (the site shows it as a link in the info window; `CITATION.cff` carries the same one).
pub const ORCID: &str = "0009-0008-0718-6561";
/// The version of this build (the workspace version, the same in every crate).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// `mzLab 1.2.3, https://github.com/Freeesta/mzlab, DOI: 10.5281/zenodo.24946752`.
pub fn text() -> String {
    format!("mzLab {VERSION}, {URL}, DOI: {}", DOI.unwrap_or("none"))
}
