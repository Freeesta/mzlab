//! One call of a role made by the user from a page, outside a conversation (`mzlab_llm::one_call`): the structure proposals of a feature card. The page
//! shows the input first, asks for the request here, sends it (or takes the answer of a recording), hands every event back for the log and reads the log.
//! Used by `mzlab/web/llm/llm-one.js`.
use mzlab_core::json::parse;
use mzlab_llm::event::Event;
use mzlab_llm::one_call::OneCall as Core;
use wasm_bindgen::prelude::*;

use crate::assist::prompts_of;
use crate::{fail, find};

/// The role, its prompt, the log and the recording of the calls of one panel.
#[wasm_bindgen]
pub struct OneCall(Core);

#[wasm_bindgen]
impl OneCall {
    /// `roles_json`: `assist-roles/1`; `prompts_json`: `[["09_structures.md","..."],...]`; `role`: the role called.
    #[wasm_bindgen(constructor)]
    pub fn new(
        provider_id: &str,
        roles_json: &str,
        prompts_json: &str,
        role: &str,
    ) -> Result<OneCall, String> {
        let prompts = prompts_of(prompts_json)?;
        Core::new(find(provider_id)?, roles_json, &prompts, role)
            .map(OneCall)
            .map_err(fail)
    }

    /// Loads a recording `llmreg/1` that answers the next requests; `strict` also compares the SHA-256 of each request.
    pub fn replay_load(&mut self, text: &str, strict: bool) -> Result<u32, String> {
        self.0.load(text, strict).map(|n| n as u32).map_err(fail)
    }

    /// The request (`{url, headers, body, auth}`, never the key) for `input_json`, the data blocks keyed by source.
    pub fn request(&mut self, input_json: &str) -> Result<String, String> {
        let input = parse(input_json.as_bytes()).map_err(fail)?;
        Ok(self.0.request(&input).map_err(fail)?.to_json())
    }

    pub fn replaying(&self) -> bool {
        self.0.replaying()
    }

    /// The event lines the recording gives for the last request.
    pub fn replayed(&mut self) -> Result<String, String> {
        let ev = self.0.replayed().map_err(fail)?;
        Ok(ev.iter().map(|e| e.to_json() + "\n").collect())
    }

    /// One normalized event line of the answer, into the log.
    pub fn event(&mut self, event_line: &str) -> Result<(), String> {
        let v = parse(event_line.as_bytes()).map_err(fail)?;
        let e = Event::from_value(&v).map_err(fail)?;
        self.0.event(&e).map_err(fail)
    }

    /// The log `llmlog/1` of the calls so far.
    pub fn log(&self) -> String {
        self.0.log().to_string()
    }
}
