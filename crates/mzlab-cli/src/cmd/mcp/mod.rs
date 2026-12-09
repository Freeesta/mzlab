//! `mzlab-cli mcp`: a stdio MCP server over the CLI. Every tool runs a command in-process (`crate::execute`), so the JSON and the exit code are
//! those of the shell; the tools come from the command table. `--share` is set only here, on the command line, never by a call.

mod config;
mod log;
mod plan;
mod rpc;
mod schema;
mod share;
mod tools;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_plan;
#[cfg(test)]
mod tests_schema;

use std::io::{BufRead, Write};
use std::path::PathBuf;

use mzlab_core::error::Error;

use crate::Outcome;
pub use config::via_app;

pub(crate) const HELP: &str = "mzlab-cli mcp: an MCP server on stdio, so a desktop assistant (Claude Desktop, Cowork) can run mzLab without a shell.

usage: mzlab-cli mcp --root FOLDER [--share none|summary|tables]
       mzlab-cli mcp --config desktop|code --root FOLDER [--share none|summary|tables] [--json]
       mzlab-cli mcp --list-tools [--json]

  --root FOLDER      every path a tool reads or writes stays inside it; the log is FOLDER/mcp-log.jsonl (created if missing)
  --share LEVEL      what a result may carry back to the assistant, fixed here and never changed by a tool: none (counts, sizes, hashes),
                     summary (default: small documents whole, else counts and the first rows), tables (derived tables up to 4 MB)
  --config CLIENT    print, and start nothing, what registers this program as the mzlab server: desktop = the block for Claude Desktop's
                     claude_desktop_config.json, code = the `claude mcp add` line of Claude Code (--json: mcp-config/1)
  --list-tools       print the tools (the `tools` of `tools/list`) and exit; one tool per command, a new command appears by itself
  --json             accepted (the server output is always JSON); with --config it gives mcp-config/1

Tools: every command except `flow run` (named by its path: flow_check), plan_propose, plan_review, plan_execute (runs only a reviewed plan
whose inputs still have the SHA-256 of the review) and read_output. Raw spectra, mzML and vendor files are never returned; nothing deletes
files, writes outside the root or opens the network. Setup: docs/agenti/mcp.md. Exit codes: 0 the input closed, 2 usage, 6 the root cannot be made.
";

/// What a client may read back from a result: nothing but counts and hashes, a capped summary (default), or the derived tables up to 4 MB.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Share {
    None,
    Summary,
    Tables,
}

impl Share {
    fn parse(s: &str) -> Option<Share> {
        match s {
            "none" => Some(Share::None),
            "summary" => Some(Share::Summary),
            "tables" => Some(Share::Tables),
            _ => None,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Share::None => "none",
            Share::Summary => "summary",
            Share::Tables => "tables",
        }
    }
}

/// The state of one server: the folder every path stays inside, the sharing level and the log.
pub(crate) struct Server {
    pub root: PathBuf,
    pub share: Share,
    pub log: log::McpLog,
}

fn usage(message: String) -> Outcome {
    Outcome::fail_error(&Error::new("err.cli.usage").with("message", message))
}

/// `mcp`: the options, then `--list-tools` prints the generated catalog or the server reads requests from stdin until it closes.
pub(crate) fn run(args: Vec<String>) -> Outcome {
    let (mut root, mut share, mut list) = (None, Share::Summary, false);
    let (mut client, mut json) = (None, false);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--list-tools" => list = true,
            "--json" => json = true,
            "--config" => client = it.next(),
            "--root" => root = it.next(),
            "--share" => match it.next().as_deref().and_then(Share::parse) {
                Some(s) => share = s,
                None => return usage("--share is none, summary or tables".into()),
            },
            "--help" => return Outcome::ok(HELP.as_bytes().to_vec()),
            _ => return usage(format!("unknown argument {a}")),
        }
    }
    if let Some(c) = client {
        let Some(r) = root else {
            return usage(
                "--config needs --root FOLDER: the only folder the assistant may read and write"
                    .into(),
            );
        };
        return match config::answer(&c, &r, share.name(), json) {
            Ok(t) => Outcome::ok(format!("{t}\n").into_bytes()),
            Err(e) => usage(e),
        };
    }
    if list {
        return Outcome::ok(rpc::list_tools_text().into_bytes());
    }
    let Some(root) = root else {
        return usage("mcp needs --root FOLDER (or --list-tools)".into());
    };
    let root = match std::fs::create_dir_all(&root).and_then(|_| std::fs::canonicalize(&root)) {
        Ok(r) => r,
        Err(e) => {
            let e = Error::new("err.cli.out")
                .with("path", &root)
                .with("detail", e);
            return Outcome::fail_error(&e);
        }
    };
    let mut server = Server {
        log: log::McpLog::new(&root),
        root,
        share,
    };
    let (stdin, stdout) = (std::io::stdin(), std::io::stdout());
    serve(&mut server, stdin.lock(), &mut stdout.lock());
    Outcome::ok(Vec::new())
}

/// One JSON-RPC message per line in, one per line out; a notification gets no answer. Ends when the input closes.
pub(crate) fn serve(server: &mut Server, input: impl BufRead, out: &mut impl Write) {
    for line in input.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let Some(answer) = rpc::handle(server, &line) else {
            continue;
        };
        if writeln!(out, "{answer}").and_then(|_| out.flush()).is_err() {
            break;
        }
    }
}
