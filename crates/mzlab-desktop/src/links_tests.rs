//! Tests of `links.rs`: which URLs stay in the window, which go to the system, which are refused.

use super::*;

#[test]
fn the_apps_own_addresses_stay_in_the_window() {
    for u in [
        "tauri://localhost/index.html",
        "http://tauri.localhost/",
        "https://tauri.localhost/static/app.css",
        "mzlab://localhost/tic?slot=1",
        "http://mzlab.localhost/rpc",
        "http://ipc.localhost/x",
        "about:blank",
        "blob:tauri://localhost/5f0e",
        "data:text/html,hi",
    ] {
        assert_eq!(decide(u), Verdict::Stay, "{u}");
    }
}

#[test]
fn web_and_mail_links_go_to_the_system() {
    for u in [
        "https://github.com/mzCommons/mzlab/releases/latest",
        "http://example.org",
        "HTTPS://doi.org/10.5281/zenodo.24946752",
        "https://pubchem.ncbi.nlm.nih.gov/#query=C6H6",
        "https://user@example.org:8443/a?b#c",
        "https://[2001:db8::1]/x",
        "mailto:someone@example.org",
    ] {
        assert_eq!(decide(u), Verdict::Outside(u.to_string()), "{u}");
    }
}

#[test]
fn a_look_alike_host_is_outside_not_the_app() {
    assert!(matches!(
        decide("https://tauri.localhost.example.org/"),
        Verdict::Outside(_)
    ));
    assert!(matches!(
        decide("https://example.org/tauri.localhost"),
        Verdict::Outside(_)
    ));
    assert!(matches!(
        decide("https://tauri.localhost@example.org/"),
        Verdict::Outside(_)
    ));
}

#[test]
fn every_other_scheme_is_refused() {
    for u in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "ftp://example.org/x",
        "vbscript:x",
        "ms-settings:display",
        "mailto:nobody",
        "https://",
        "https:///x",
        "",
        "no-scheme",
        "https://exa mple.org",
        "https://example.org/\n",
    ] {
        assert_eq!(decide(u), Verdict::Refuse, "{u:?}");
    }
}

#[test]
fn only_outside_links_are_opened() {
    assert!(open_outside("file:///etc/passwd").is_err());
    assert!(open_outside("tauri://localhost/").is_err());
}

#[test]
fn the_engine_answers_only_the_app_origin() {
    assert_eq!(allow_origin(None), Some(PAGE_ORIGIN));
    for o in [
        "tauri://localhost",
        "http://tauri.localhost",
        "mzlab://localhost",
        "HTTP://MZLAB.localhost",
    ] {
        assert!(
            allow_origin(Some(o)).is_some_and(|a| a.eq_ignore_ascii_case(o)),
            "{o}"
        );
    }
    for o in [
        "null",
        "https://evil.org",
        "http://tauri.localhost.evil.org",
        "http://localhost:8080",
        "tauri://evil",
        "",
    ] {
        assert_eq!(allow_origin(Some(o)), None, "{o}");
    }
}
