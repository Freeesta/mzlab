//! Where a link of the page may go. The app window shows only the app: a link to the outside (`target="_blank"`, `window.open`, a plain
//! navigation) is handed to the system's default browser, anything else foreign is refused. Pure rule here; the Tauri glue is in `startup.rs`.

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// What to do with a URL the page asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// One of the app's own addresses: the webview loads it.
    Stay,
    /// A web or mail link: the system opens it, the webview does not.
    Outside(String),
    /// Any other scheme (`file:`, `javascript:`, a program's own protocol): nothing happens, it is logged.
    Refuse,
}

/// Hosts the app itself is served from (the page, the engine protocol, Tauri's IPC), on every system.
const OWN_HOSTS: [&str; 4] = [
    "tauri.localhost",
    "mzlab.localhost",
    "ipc.localhost",
    "localhost",
];

pub fn decide(url: &str) -> Verdict {
    if url.is_empty() || url.chars().any(|c| c.is_control() || c == ' ') {
        return Verdict::Refuse;
    }
    let Some((scheme, rest)) = url.split_once(':') else {
        return Verdict::Refuse;
    };
    match scheme.to_ascii_lowercase().as_str() {
        "tauri" | "mzlab" | "ipc" | "about" | "blob" | "data" => Verdict::Stay,
        "http" | "https" => match host(rest) {
            Some(h) if OWN_HOSTS.contains(&h.as_str()) => Verdict::Stay,
            Some(_) => Verdict::Outside(url.to_string()),
            None => Verdict::Refuse,
        },
        "mailto" if rest.contains('@') => Verdict::Outside(url.to_string()),
        _ => Verdict::Refuse,
    }
}

/// The host of `//user@host:port/path`, lower case; None when there is none.
fn host(rest: &str) -> Option<String> {
    let after = rest.strip_prefix("//")?;
    let authority = after.split(['/', '?', '#']).next()?;
    let hostport = authority.rsplit('@').next()?;
    let h = if let Some(v6) = hostport.strip_prefix('[') {
        v6.split(']').next()?
    } else {
        hostport.split(':').next()?
    };
    (!h.is_empty()).then(|| h.to_ascii_lowercase())
}

/// Tests only: with `MZLAB_OPEN_LOG=<file>` the URL is appended to that file and no program is started.
fn test_log() -> Option<PathBuf> {
    std::env::var_os("MZLAB_OPEN_LOG").map(PathBuf::from)
}

/// Variables an AppImage sets for its own libraries: the browser must not inherit them.
#[cfg(target_os = "linux")]
const APPIMAGE_ENV: [&str; 9] = [
    "LD_LIBRARY_PATH",
    "LD_PRELOAD",
    "GTK_PATH",
    "GIO_MODULE_DIR",
    "GDK_PIXBUF_MODULE_FILE",
    "GSETTINGS_SCHEMA_DIR",
    "PYTHONHOME",
    "PYTHONPATH",
    "QT_PLUGIN_PATH",
];

/// Hands a URL that `decide` called `Outside` to the system's default handler. The URL is one argument of a fixed command, never a shell line.
pub fn open_outside(url: &str) -> std::io::Result<()> {
    if !matches!(decide(url), Verdict::Outside(_)) {
        return Err(std::io::Error::other("not an outside link"));
    }
    if let Some(log) = test_log() {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)?;
        return writeln!(f, "{url}");
    }
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("/usr/bin/open");
        c.arg(url);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        // not `cmd /c start`: no shell reads the URL
        let mut c = Command::new("rundll32.exe");
        c.arg("url.dll,FileProtocolHandler").arg(url);
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        #[cfg(target_os = "linux")]
        if std::env::var_os("APPIMAGE").is_some() {
            for k in APPIMAGE_ENV {
                c.env_remove(k);
            }
        }
        c
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
}

#[cfg(test)]
mod tests {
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
            "https://github.com/Freeesta/mzlab/releases/latest",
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
}
