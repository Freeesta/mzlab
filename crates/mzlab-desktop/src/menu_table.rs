//! The menu bar of the app as data (macOS shows it; `menu.rs` builds the native menu from this table). Every `Page` item is an action the page
//! already has (`shim/desktop-menu.js` runs it by the id); every `Native` item is handled here. No webview needed: the table is tested on its own.

/// Who runs an item when it is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    /// The page: the id is emitted as the `menu-action` event and `shim/desktop-menu.js` answers it.
    Page,
    /// This side (`menu.rs`).
    Native,
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub id: &'static str,
    pub label: &'static str,
    /// Tauri accelerator text (`CmdOrCtrl+O`); none for an item without a key.
    pub accel: Option<&'static str>,
    pub run: Run,
}

/// The system's own items (undo, copy, hide, quit…): they keep the system's labels and keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Std {
    About,
    Services,
    Hide,
    HideOthers,
    ShowAll,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Fullscreen,
    Minimize,
    Maximize,
    CloseWindow,
}

#[derive(Clone, Copy, Debug)]
pub enum Entry {
    Item(Item),
    Std(Std),
    Sub(&'static str, &'static [Entry]),
    Sep,
}

pub struct Menu {
    pub title: &'static str,
    pub entries: &'static [Entry],
}

const fn page(id: &'static str, label: &'static str, accel: Option<&'static str>) -> Entry {
    Entry::Item(Item {
        id,
        label,
        accel,
        run: Run::Page,
    })
}
const fn native(id: &'static str, label: &'static str, accel: Option<&'static str>) -> Entry {
    Entry::Item(Item {
        id,
        label,
        accel,
        run: Run::Native,
    })
}

/// The menus, left to right after the application menu (`mzLab`). Flow is hidden in the interface, so it has no entry here.
pub const MENUS: &[Menu] = &[
    Menu {
        title: "mzLab",
        entries: &[
            Entry::Std(Std::About),
            Entry::Sep,
            page("app.settings", "Settings…", Some("CmdOrCtrl+,")),
            Entry::Sep,
            Entry::Std(Std::Services),
            Entry::Sep,
            Entry::Std(Std::Hide),
            Entry::Std(Std::HideOthers),
            Entry::Std(Std::ShowAll),
            Entry::Sep,
            Entry::Std(Std::Quit),
        ],
    },
    Menu {
        title: "File",
        entries: &[
            page("file.open", "Open Files…", Some("CmdOrCtrl+O")),
            page("file.folder", "Open Folder…", Some("CmdOrCtrl+Shift+O")),
            Entry::Sub(
                "Try Example Files",
                &[
                    page("file.example.full", "Full scan series", None),
                    page("file.example.ms2", "MS2 spectra", None),
                    page("file.example.mrm", "MRM standards", None),
                    page("file.example.hrms", "High-resolution series", None),
                ],
            ),
            Entry::Sep,
            page("file.export", "Export Report…", Some("CmdOrCtrl+E")),
            Entry::Sep,
            page(
                "file.closeall",
                "Close All Files",
                Some("CmdOrCtrl+Shift+W"),
            ),
            Entry::Std(Std::CloseWindow),
        ],
    },
    Menu {
        title: "Edit",
        entries: &[
            Entry::Std(Std::Undo),
            Entry::Std(Std::Redo),
            Entry::Sep,
            Entry::Std(Std::Cut),
            Entry::Std(Std::Copy),
            Entry::Std(Std::Paste),
            Entry::Std(Std::SelectAll),
        ],
    },
    Menu {
        title: "View",
        entries: &[
            page("view.data", "Data", Some("CmdOrCtrl+1")),
            page("view.draw", "Drawing", Some("CmdOrCtrl+2")),
            Entry::Sep,
            page(
                "view.sidebar",
                "Show or Hide Side Panels",
                Some("CmdOrCtrl+B"),
            ),
            Entry::Sub(
                "Theme",
                &[
                    page("view.theme.auto", "Match System", None),
                    page("view.theme.light", "Light", None),
                    page("view.theme.dark", "Dark", None),
                ],
            ),
            Entry::Sep,
            native("view.zoom.in", "Zoom In", Some("CmdOrCtrl+=")),
            native("view.zoom.out", "Zoom Out", Some("CmdOrCtrl+-")),
            native("view.zoom.reset", "Actual Size", Some("CmdOrCtrl+0")),
            Entry::Sep,
            Entry::Std(Std::Fullscreen),
        ],
    },
    Menu {
        title: "Window",
        entries: &[Entry::Std(Std::Minimize), Entry::Std(Std::Maximize)],
    },
    Menu {
        title: "Help",
        entries: &[
            page("help.tour", "Take the Tour", None),
            Entry::Sep,
            native("help.cite", "How to Cite mzLab…", None),
            Entry::Sep,
            page("help.update", "Check for Updates…", None),
            page("help.bug", "Report a Problem…", None),
            page("help.suggest", "Send a Suggestion…", None),
            native("help.site", "mzLab Website", None),
        ],
    },
];

/// Every item of the table, submenus included.
pub fn items() -> Vec<Item> {
    fn walk(es: &[Entry], out: &mut Vec<Item>) {
        for e in es {
            match e {
                Entry::Item(i) => out.push(*i),
                Entry::Sub(_, sub) => walk(sub, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    for m in MENUS {
        walk(m.entries, &mut out);
    }
    out
}

/// The zoom the next «Zoom In/Out» gives (a step of 10 %, between 50 % and 300 %); 1.0 is the actual size.
pub fn zoom_step(now: f64, dir: i32) -> f64 {
    if dir == 0 {
        return 1.0;
    }
    (((now + 0.1 * f64::from(dir)) * 10.0).round() / 10.0).clamp(0.5, 3.0)
}

/// The website the Help menu opens.
pub const SITE: &str = "https://freeesta.github.io/mzlab/";

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_and_keys_are_unique() {
        let all = items();
        let ids: HashSet<_> = all.iter().map(|i| i.id).collect();
        assert_eq!(ids.len(), all.len(), "an id is used twice");
        let keys: Vec<_> = all.iter().filter_map(|i| i.accel).collect();
        let set: HashSet<_> = keys.iter().collect();
        assert_eq!(set.len(), keys.len(), "a key is used twice");
    }

    #[test]
    fn no_flow_entry() {
        for i in items() {
            assert!(
                !i.id.contains("flow") && !i.label.to_lowercase().contains("flow"),
                "{}",
                i.id
            );
        }
    }

    /// Every item the page must answer has its line in the shim, and the shim has no line that the menu never sends.
    #[test]
    fn page_items_match_the_shim() {
        let js =
            std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/shim/desktop-menu.js"))
                .expect("shim/desktop-menu.js");
        let in_shim: HashSet<String> = js
            .lines()
            .filter_map(|l| l.trim().strip_prefix("\"")) // a table line: `"file.open": ...`
            .filter_map(|l| l.split_once("\":").map(|(id, _)| id.to_string()))
            .collect();
        let page: HashSet<String> = items()
            .iter()
            .filter(|i| i.run == Run::Page)
            .map(|i| i.id.to_string())
            .collect();
        assert_eq!(page, in_shim);
    }

    #[test]
    fn zoom_steps_stay_in_range() {
        assert!((zoom_step(1.0, 1) - 1.1).abs() < 1e-9);
        assert!((zoom_step(1.1, -1) - 1.0).abs() < 1e-9);
        assert_eq!(zoom_step(3.0, 1), 3.0);
        assert_eq!(zoom_step(0.5, -1), 0.5);
        assert_eq!(zoom_step(2.3, 0), 1.0);
    }
}
