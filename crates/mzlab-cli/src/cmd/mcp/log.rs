//! `ROOT/mcp-log.jsonl`: every call and every payload as `llmlog/1` lines (`tool_call_start` and `tool_call_end`), with the SHA-256 and size of
//! the arguments and of what was returned, so the user can see what a client was given. Appended as the calls happen; a failed write never stops a call.

use std::io::Write;
use std::path::{Path, PathBuf};

use mzlab_core::budget::sha256_hex;
use mzlab_core::jsonb::{text, write};
use mzlab_llm::log::Log;

/// The log's name inside the root.
pub(crate) const LOG_FILE: &str = "mcp-log.jsonl";

pub(crate) struct McpLog {
    file: PathBuf,
    log: Log,
    turn: u32,
}

fn quote(s: &str) -> String {
    write(&text(s))
}

impl McpLog {
    pub(crate) fn new(root: &Path) -> McpLog {
        McpLog {
            file: root.join(LOG_FILE),
            log: Log::new(),
            turn: 0,
        }
    }

    fn append(&mut self) {
        let line = format!("{}\n", self.log.last());
        let f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file);
        if let Ok(mut f) = f {
            let _ = f.write_all(line.as_bytes());
        }
    }

    /// The call of `tool` with these arguments (their hash and size, not their text).
    pub(crate) fn call(&mut self, tool: &str, args: &str) {
        self.turn += 1;
        let json = format!(
            "{{\"args_bytes\":{},\"args_sha256\":\"{}\"}}",
            args.len(),
            sha256_hex(args.as_bytes())
        );
        let f = [
            ("id", quote(&self.turn.to_string())),
            ("name", quote(tool)),
            ("json", quote(&json)),
        ];
        if self.log.record(self.turn, "tool_call_start", &f).is_ok() {
            self.append();
        }
    }

    /// What the last call returned to the client: exit code, size and SHA-256 of the payload, and the level it was shared at.
    pub(crate) fn payload(&mut self, tool: &str, exit: u8, payload: &str, share: &str) {
        let json = format!(
            "{{\"bytes\":{},\"exit\":{exit},\"sha256\":\"{}\",\"share\":\"{share}\"}}",
            payload.len(),
            sha256_hex(payload.as_bytes())
        );
        let f = [
            ("id", quote(&self.turn.to_string())),
            ("name", quote(tool)),
            ("json", quote(&json)),
        ];
        if self.log.record(self.turn, "tool_call_end", &f).is_ok() {
            self.append();
        }
    }
}
