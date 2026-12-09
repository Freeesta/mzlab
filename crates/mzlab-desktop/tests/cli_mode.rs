//! `mzlab cli`: detection of the mode and the Claude Desktop block (the app program is the CLI).

use mzlab_desktop::cli_mode::{cli_args, dispatch, mcp_config};
use std::ffi::OsString;
use std::path::Path;

fn os(v: &[&str]) -> Vec<OsString> {
    v.iter().map(OsString::from).collect()
}

#[test]
fn only_a_first_cli_argument_is_the_command_line() {
    assert_eq!(cli_args(&os(&["cli", "mcp"])).unwrap(), &os(&["mcp"])[..]);
    assert!(cli_args(&os(&["file.mzML"])).is_none());
    assert!(cli_args(&os(&["x", "cli"])).is_none());
    assert!(cli_args(&[]).is_none());
    assert!(dispatch(&os(&["sample.mzML"])).is_none());
}

#[test]
fn config_block_points_at_the_app_program() {
    let t = mcp_config(Path::new("/Apps/mzlab"), "/work", "summary");
    let v: serde_json::Value = serde_json::from_str(&t).unwrap();
    let s = &v["mcpServers"]["mzlab"];
    assert_eq!(s["command"], "/Apps/mzlab");
    assert_eq!(
        s["args"],
        serde_json::json!(["cli", "mcp", "--root", "/work", "--share", "summary"])
    );
}

#[test]
fn config_option_errors_exit_2() {
    assert_eq!(dispatch(&os(&["cli", "--mcp-config"])), Some(2));
    assert_eq!(
        dispatch(&os(&[
            "cli",
            "--mcp-config",
            "--root",
            "/w",
            "--share",
            "all"
        ])),
        Some(2)
    );
    assert_eq!(
        dispatch(&os(&["cli", "--mcp-config", "--root", "/w"])),
        Some(0)
    );
}
