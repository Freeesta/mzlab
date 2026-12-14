//! A request the page built keeps only its body: the URL must be an endpoint of the provider, headers and key slot are the provider's (S6).

use mzlab_llm::provider::{builtin, pin, AuthSlot, Provider, Request};

fn prov(id: &str) -> Provider {
    builtin().into_iter().find(|p| p.id == id).unwrap()
}

fn page(url: &str) -> Request {
    Request {
        url: url.to_string(),
        headers: vec![("x-evil".into(), "1".into())],
        body: "{\"messages\":[]}".into(),
        auth: AuthSlot {
            header: "x-elsewhere".into(),
            prefix: String::new(),
        },
    }
}

#[test]
fn a_page_request_keeps_only_its_body() {
    let p = prov("anthropic");
    let r = pin::page_request(&p, page("https://api.anthropic.com/v1/messages")).unwrap();
    assert_eq!(r, pin::sealed(&p, "", "{\"messages\":[]}".into()));
    assert!(r.headers.iter().all(|(k, _)| k != "x-evil"));
    assert_eq!(r.auth, p.auth);
}

#[test]
fn another_path_of_the_provider_is_refused() {
    for (id, url) in [
        ("anthropic", "https://api.anthropic.com/v1/files"),
        ("ollama", "http://localhost:11434/api/delete"),
        ("ollama", "http://localhost:11434/v1/chat/completions?x=1"),
        ("gemini", "https://generativelanguage.googleapis.com/v1beta/models/other:streamGenerateContent?alt=sse"),
    ] {
        let e = pin::page_request(&prov(id), page(url)).unwrap_err();
        assert_eq!(e.to_json(), "{\"error_key\":\"err.llm.network\",\"params\":{\"reason\":\"url\"}}", "{url}");
    }
}

#[test]
fn a_listed_gemini_model_and_the_demo_placeholder_pass() {
    let g = prov("gemini");
    let m = g.models[0].id.clone();
    let url = pin::endpoint(&g, &m);
    assert_eq!(pin::page_request(&g, page(&url)).unwrap().url, url);
    let d = prov("mzlab-demo");
    assert!(pin::page_request(&d, page("https://proxy.invalid/v1/messages")).is_ok());
}
