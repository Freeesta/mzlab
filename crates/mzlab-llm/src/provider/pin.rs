//! What of a request the page may choose: only its body (the message fields). The URL, headers and key slot come from the provider itself, so a
//! script in the app window cannot send the stored key, or a POST to a local server (`ollama`), to a path of its choosing (S6 of the security study).

use mzlab_core::error::{Error, Result};

use super::{Adapter, Provider, Request};

/// The one URL a request of `p` for `model` goes to.
pub fn endpoint(p: &Provider, model: &str) -> String {
    match p.adapter {
        Adapter::Anthropic => format!("{}/v1/messages", p.base_url),
        Adapter::OpenAiCompat => format!("{}/chat/completions", p.base_url),
        Adapter::Gemini => format!(
            "{}/v1beta/models/{model}:streamGenerateContent?alt=sse",
            p.base_url
        ),
    }
}

/// The request of `p` for `model` with `body`: the provider's URL, headers and key slot.
pub fn sealed(p: &Provider, model: &str, body: String) -> Request {
    let mut headers = vec![
        ("content-type".to_string(), "application/json".to_string()),
        ("accept".to_string(), "text/event-stream".to_string()),
    ];
    headers.extend(p.extra_headers.iter().cloned());
    Request {
        url: endpoint(p, model),
        headers,
        body,
        auth: p.auth.clone(),
    }
}

/// A request the page built (`llm/send` with `request`), kept only if its URL is an endpoint of `p` (any of its models), and rebuilt from `p` with
/// the page's body: its own headers and key slot are dropped. Another URL → `err.llm.network` (`reason=url`).
pub fn page_request(p: &Provider, page: Request) -> Result<Request> {
    let model = match p.adapter {
        Adapter::Gemini => p
            .models
            .iter()
            .map(|m| m.id.as_str())
            .find(|m| endpoint(p, m) == page.url),
        _ => (endpoint(p, "") == page.url).then_some(""),
    };
    match model {
        Some(m) => Ok(sealed(p, m, page.body)),
        None => Err(Error::new("err.llm.network").with("reason", "url")),
    }
}
