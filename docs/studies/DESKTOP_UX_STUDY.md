# Study: the desktop app as a well-behaved desktop program

9 Dec 2026. Owner's question: the app's manners (saving at close, updates, settings, dragging the window, traffic lights, logo) were fixed one at a time as he met them; is there a researched picture of what a desktop app at its best does, and what is still missing here?

Method: the platform guidelines were read on their pages (Apple Human Interface Guidelines for macOS, Microsoft's Windows app guidance, the Tauri 2 documentation), then compared with the code of `crates/mzlab-desktop` and `mzlab/web` on main `31b7b39`. Status of each claim: **V** = read on the page or in the code, **T** = to try in a real window first (the cloud has no Mac or Windows window; the prompt of the row says so). Behaviour of other apps (VS Code, Figma, Linear, Obsidian, Claude, Skyline, MZmine) is from memory and marked **U**: it is used only as an example, never as the reason for a row.

## Short answer
1. The app is already right on the big things: one native engine, files never copied, single instance, file associations, updates that roll back, a header that drags the window and zooms on double click.
2. What is missing is the layer users never name but always feel: the window forgets its size and place, half-screen snapping is blocked by the minimum size, there is no list of recent files, links may not open, the browser shows through (reload, its right-click menu), Windows users get a home-made title bar without the system's behaviours, and a long job gives no sign outside the window.
3. One real risk of lost work was found on the way: a file that shrinks or whose disk goes away while it is memory-mapped ends the process (`mapped.rs` says so in its SAFETY note).
4. 17 queue rows, in order below. The owner answered the four product choices on 9 Dec 2026 (section 5).

## 1. What the platforms ask
| Area | Rule | Source | |
|---|---|---|---|
| Launch | "Launch instantly"; no splash on macOS; "Restore the previous state when your app restarts so people can continue where they left off... display windows in the same state and location in which people left them" | HIG Launching | V |
| Windows | "Avoid creating custom window UI... Doing so without perfectly matching the system's look and behavior can make your app feel broken"; windows adapt to different sizes; inactive windows look different | HIG Windows | V |
| Full screen | system full screen, Control-Command-F, the user chooses when to enter and leave | HIG Going full screen | V |
| Settings | "Minimize the number of settings"; defaults that suit most people; "an app can detect whether people are currently using Dark Mode"; no custom copies of systemwide settings; Command-Comma; settings item in the App menu, not in the toolbar | HIG Settings | V |
| Notifications | consent first; one notification per event; errors are alerts, not notifications; nothing when the app is in front; a badge only counts unread notifications | HIG Notifications | V |
| Dock menu | high-value items such as recent windows or documents, also reachable elsewhere | HIG Dock menus | V |
| Windows title bar | 32 px high; every empty part drags; double click maximises; right click on an empty part shows the system window menu; elements go semi-transparent when the window is inactive; caption glyphs from Segoe Fluent; high-contrast colours from the system | Microsoft, Title bar design | V |
| Snap layouts | a custom title bar must answer `WM_NCHITTEST` with `HTMAXBUTTON` over its maximise button; minimum window width at most 500 effective pixels (330 advised) or the window does not snap | Microsoft, Snap layout menu | V |
| Windows 11 | test 1/2, 1/3, 1/4 snaps; let the system draw border, shadow, rounded corners; dark and light; state restore; keyboard, 200 % text, Narrator | Microsoft, Make apps great for Windows 11 | V |
| WebView2 | default installer mode downloads the runtime (needs internet); `offlineInstaller` embeds it (+127 MB) | Tauri, Windows installer | V |
| Links | a Tauri webview has no tab: `target="_blank"` and `window.open` are dropped by WKWebView and WebKitGTK unless a new-window handler or the opener plugin sends them to the system browser | several Tauri app bug reports | T |
| Good apps | reopen where you left (VS Code, Obsidian, Figma), a start page with recent files (Skyline, VS Code), File > Open Recent everywhere | memory | U |

## 2. Today against the rules
| Area | Today (file) | Gap | Row |
|---|---|---|---|
| Open file disappears | `mapped.rs`: read-only `memmap2`; a truncated file or a lost disk is "an I/O fault of this process" | the app dies with everything on screen | APP-FILE-GONE-SAFE |
| Links | 16 page scripts use `target="_blank"` or `window.open` (bug report, new version, citation, help); no handler, no opener plugin | probably inert in the app (T) | APP-EXTERNAL-LINKS |
| Window state | `startup.rs`: always 1400 x 900, nothing saved | larger than a 1366 x 768 screen; size, place and maximised state forgotten | APP-WINDOW-STATE |
| Minimum size | `startup.rs`: 900 x 600 | no half-screen snap or tile on laptops (a half is 683 to 768 px) | APP-MIN-SIZE-SNAP |
| Recent files | none; every start is empty (`QQRESET.cold()`) | the user finds the same files again by hand every day | APP-RECENT-FILES |
| Resume | cold start wipes the session by design | HIG asks to restore; a product choice | APP-RESUME-SESSION |
| Browser showing through | no global context-menu or reload-key handling in the shim | Reload / Back / Save as / Print menus, F5, Ctrl+R, find bar (T) | APP-WEBVIEW-MANNERS |
| Windows title bar | `decorations(false)` + HTML buttons (`desktop-shim.js`) | no Snap Layouts fly-out, no system menu, no inactive look | APP-WIN-CAPTION-NATIVE |
| Keys on Windows / Linux | the native menu of PR 4357 is macOS only | Ctrl+O, Ctrl+comma, F11... have no owner | APP-KEYS-WIN-LINUX |
| Long jobs, window hidden | page polls every 300 ms; no activity assertion, no sleep inhibit | throttled timers, the laptop sleeps mid-conversion (T) | APP-BUSY-AWAKE |
| Long jobs, sign outside | none (`busy.rs` knows the jobs) | no Dock / taskbar progress, no sign at the end | APP-JOB-DONE-SIGNAL |
| First paint | window shown at once, background set by the page | white flash in dark theme; native dialogs ignore the app theme | APP-START-NO-FLASH |
| Exports | `<a download>` blobs (`ordine.js`, `export-pezzi.js`); only mzML uses the save dialog | no word on where the file went (T: what each OS does) | APP-SAVE-FEEDBACK |
| Theme default | `index.html`: light unless chosen; Auto exists | HIG: follow the system | APP-THEME-DEFAULT-AUTO |
| Computer without internet | Windows: default `downloadBootstrapper`; macOS and Linux never checked offline | Windows install fails with no internet and no WebView2 | APP-INSTALL-OFFLINE |
| Linux frame | `decorations(false)` | resize edges, shadow, tiling under GNOME / KDE never checked | APP-LINUX-FRAME-CHECK |
| OS accessibility | `docs/agenti/accessibility.md` covers the page with axe | the app's own parts (window buttons, OS contrast, 200 % text) unchecked | APP-A11Y-OS-FOLLOW |

## 3. Order
Lost work first, then what every user meets daily, then platform polish: APP-FILE-GONE-SAFE, APP-EXTERNAL-LINKS, APP-WINDOW-STATE, APP-MIN-SIZE-SNAP, APP-INSTALL-OFFLINE, APP-RECENT-FILES, APP-RESUME-SESSION, APP-WEBVIEW-MANNERS, APP-WIN-CAPTION-NATIVE, APP-KEYS-WIN-LINUX, APP-BUSY-AWAKE, APP-JOB-DONE-SIGNAL, APP-START-NO-FLASH, APP-THEME-DEFAULT-AUTO, APP-SAVE-FEEDBACK, APP-LINUX-FRAME-CHECK, APP-A11Y-OS-FOLLOW.

## 4. Already under way, not repeated here
Native macOS menu bar with Cmd+, Cmd+O, Cmd+W (PR 4357); close questions (PR 4393 and its rows APP-QUIT-JOBS, APP-QUIT-RESULTS, APP-SETTINGS-KEPT, APP-QUIT-REAL-WINDOW); install at close (PR 4400); safe relaunch (APP-UPDATE-SAFE-RELAUNCH); name `mzLab` in the bundle (PR 4397); About box (PR 4406); text size (PR 4351); logo and header (PR 4405); fewer settings, Choose samples, traffic lights and dragging, Drawing bar (other chats); signing (APP-SIGN-NOTARISE, WINDOWS-SIGN-VERIFY); 3D dialog under the traffic lights (M3D-MAC-TITLEBAR).

## 5. Owner's choices (9 Dec 2026)
- **Start**: the app starts empty with a "Reopen last session" button (not automatic). Row APP-RESUME-SESSION.
- **Theme**: a new install follows the system's light or dark mode. Row APP-THEME-DEFAULT-AUTO.
- **System notification at the end of a long job**: not for now; the sign on the icon is enough (APP-JOB-DONE-SIGNAL). No row.
- **No internet**: the app must install from a USB stick on a computer that is never online, on Windows, macOS and Linux. Row APP-INSTALL-OFFLINE (Windows offline installer with WebView2 inside, +127 MB; macOS and Linux proved offline).

## 6. Decided here, no row
- **One window.** HIG: "Avoid opening new windows as default behavior". The Data view already compares files in panels; a second window would double the engine state. Stays single instance.
- **Closing the window quits** on every system: right for a one-window app.
- **No splash screen**: HIG says macOS needs none; the page's own progressive start is the launch screen.
- **Errors stay in the window** (alerts, `err.*` keys), never as system notifications.

## Sources
HIG: Windows, Launching, Settings, Notifications, Going full screen, Dock menus (developer.apple.com/design/human-interface-guidelines). Microsoft Learn: Title bar design (`windows/apps/design/basics/titlebar-design`), Support snap layouts (`windows/apps/desktop/modernize/apply-snap-layout-menu`), Make apps great for Windows 11 (`windows/apps/get-started/make-apps-great-for-windows`). Tauri 2: Windows installer (`v2.tauri.app/distribute/windows-installer`), `WindowConfig` (`docs.rs/tauri-utils`), window API reference, window-state and opener plugins. Snap Layouts in a frameless Tauri window: dev.to/zbrooklyn (author's claims, to verify).
