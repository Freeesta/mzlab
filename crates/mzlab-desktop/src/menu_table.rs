//! The menu bar of the app as data (macOS shows it; `menu.rs` builds the native menu from this table). Every `Page` item is an action the page
//! already has (`shim/desktop-menu.js` runs it by the id); every `Native` item is handled here. No webview needed: the table is tested on its own.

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

// One constant per menu, in the order of the bar (after the application menu `mzLab`).
const APP: &[Entry] = &[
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
];

const FILE: &[Entry] = &[
    page("file.open", "Open Files…", Some("CmdOrCtrl+O")),
    page("file.folder", "Open Folder…", Some("CmdOrCtrl+Shift+O")),
    Entry::Sub(
        "Try Example Files",
        &[
            Entry::Sub(
                "LC · Low Resolution",
                &[
                    page("file.example.full", "Full scan series", None),
                    page("file.example.ms2", "MS2 spectra", None),
                    page("file.example.mrm", "MRM standards", None),
                ],
            ),
            Entry::Sub(
                "LC · High Resolution",
                &[page("file.example.hrms", "High-resolution series", None)],
            ),
            Entry::Sub("GC", &[page("file.example.gc", "GC-MS (EI) run", None)]),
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
];

const EDIT: &[Entry] = &[
    Entry::Std(Std::Undo),
    Entry::Std(Std::Redo),
    Entry::Sep,
    Entry::Std(Std::Cut),
    Entry::Std(Std::Copy),
    Entry::Std(Std::Paste),
    Entry::Std(Std::SelectAll),
];

const VIEW: &[Entry] = &[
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
];

const WINDOW: &[Entry] = &[Entry::Std(Std::Minimize), Entry::Std(Std::Maximize)];

const HELP: &[Entry] = &[
    page("help.tour", "Take the Tour", None),
    Entry::Sep,
    native("help.cite", "How to Cite mzLab…", None),
    Entry::Sep,
    page("help.update", "Check for Updates…", None),
    page("help.bug", "Report a Problem…", None),
    page("help.suggest", "Send a Suggestion…", None),
    native("help.site", "mzLab Website", None),
];

/// The menus, left to right after the application menu (`mzLab`). Flow is hidden in the interface, so it has no entry here.
pub const MENUS: &[Menu] = &[
    Menu {
        title: "mzLab",
        entries: APP,
    },
    Menu {
        title: "File",
        entries: FILE,
    },
    Menu {
        title: "Edit",
        entries: EDIT,
    },
    Menu {
        title: "View",
        entries: VIEW,
    },
    Menu {
        title: "Window",
        entries: WINDOW,
    },
    Menu {
        title: "Help",
        entries: HELP,
    },
];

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

/// Windows and Linux have no menu bar: they get the same keys through the page (`shim/desktop-menu.js`). macOS binds them in its menu;
/// its list only feeds the shortcuts help (`help_keys`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Mac,
    Windows,
    Linux,
}

/// One key: the item it runs (`std.*` for the system's own items) and the combination, `Ctrl+Shift+O` style.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Key {
    pub id: &'static str,
    pub combo: String,
}

/// Items whose key the page already has everywhere (`mzlab/web/azioni-tasti.js`: Ctrl+O, Ctrl+E), so the shim must not run them a second time.
pub const PAGE_OWNS: &[&str] = &["file.open", "file.export"];
/// Items with a key on macOS and none here, and why (a test fails for any other).
pub const NO_KEY_HERE: &[(&str, &str)] = &[
    (
        "view.zoom.in",
        "the zoom of the interface is the page's own (Ctrl and +)",
    ),
    (
        "view.zoom.out",
        "the zoom of the interface is the page's own (Ctrl and -)",
    ),
    (
        "view.zoom.reset",
        "the zoom of the interface is the page's own (Ctrl and 0)",
    ),
];

/// The keys of a system, derived from the table: Cmd stays Cmd on macOS and becomes Ctrl elsewhere; the system's own items have the keys
/// written here (macOS: Ctrl+Cmd+F full screen, Cmd+W close, Cmd+Q quit; elsewhere F11, Ctrl+W, Ctrl+Q on Linux only; Alt+F4 is the system's).
pub fn keys(os: Os) -> Vec<Key> {
    let cmd = if os == Os::Mac { "Cmd" } else { "Ctrl" };
    let mut out: Vec<Key> = items()
        .into_iter()
        .filter(|i| i.run == Run::Page && !PAGE_OWNS.contains(&i.id))
        .filter_map(|i| {
            i.accel.map(|a| Key {
                id: i.id,
                combo: a.replace("CmdOrCtrl", cmd),
            })
        })
        .collect();
    let std = |id, combo: &str| Key {
        id,
        combo: combo.to_string(),
    };
    if os == Os::Mac {
        out.push(std("std.fullscreen", "Ctrl+Cmd+F"));
        out.push(std("std.close", "Cmd+W"));
        out.push(std("std.quit", "Cmd+Q"));
        return out;
    }
    out.push(std("std.fullscreen", "F11"));
    out.push(std("std.close", "Ctrl+W"));
    if os == Os::Linux {
        out.push(std("std.quit", "Ctrl+Q"));
    }
    out
}

/// The list of the shortcuts help: `keys` plus the three zoom keys of the interface. They are not in `keys` because the shim (Windows, Linux) and
/// the native menu (macOS) already bind them; the help only has to show them with the modifier of the system.
pub fn help_keys(os: Os) -> Vec<Key> {
    let cmd = if os == Os::Mac { "Cmd" } else { "Ctrl" };
    let mut out = keys(os);
    out.extend(
        items()
            .into_iter()
            .filter(|i| i.id.starts_with("view.zoom."))
            .filter_map(|i| {
                i.accel.map(|a| Key {
                    id: i.id,
                    combo: a.replace("CmdOrCtrl", cmd),
                })
            }),
    );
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
pub const SITE: &str = "https://mzcommons.github.io/mzlab/";

#[cfg(test)]
#[path = "menu_table_tests.rs"]
mod tests;
