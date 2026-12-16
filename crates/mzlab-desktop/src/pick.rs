//! The files of the disk the page asks for: the system file dialog, a folder dialog for a dataset folder (an Agilent `.D`), and the files dropped on
//! the window. Each path is registered with the engine (`State::pick`) and the page gets only its number, name and size, never the path.

use std::path::PathBuf;
use std::sync::Arc;

use mzlab_desktop::dropped::Dropped;
use mzlab_desktop::recent::Kind;
use mzlab_desktop::{dialog, opening, State};
use serde::Serialize;

#[derive(Serialize, Clone)]
pub(crate) struct PickedFile {
    id: u32,
    name: String,
    size: u64,
    /// the error of a `.zip` that could not be opened (`{error_key, params}` as text)
    #[serde(skip_serializing_if = "Option::is_none")]
    err: Option<String>,
}

/// The files of the paths the page gave. A `.zip` is inflated first (`State::pick_zip`); one that cannot be opened is a stand-in of its own name with `err`
/// (id 0), so the page tells it in its own notice like any other file that failed (`zip-open.js`).

impl PickedFile {
    pub(crate) fn new(id: u32, name: String, size: u64) -> Self {
        Self {
            id,
            name,
            size,
            err: None,
        }
    }
}

pub(crate) fn register(state: &State, paths: Vec<PathBuf>) -> Vec<PickedFile> {
    let mut out = Vec::new();
    for p in paths {
        if p.is_dir() {
            // a dataset folder of the last session (an Agilent or Bruker `.D`): its files, named from the folder's parent
            match state.pick_folder(&p) {
                Ok(v) => out.extend(v.into_iter().map(|(id, name, size)| PickedFile {
                    id,
                    name,
                    size,
                    err: None,
                })),
                Err(e) => out.push(PickedFile {
                    id: 0,
                    name: p
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    size: 0,
                    err: Some(e.to_json()),
                }),
            }
        } else if opening::is_zip(&p) {
            match state.pick_zip(&p) {
                Ok(v) => out.extend(v.into_iter().map(|(id, name, size)| PickedFile {
                    id,
                    name,
                    size,
                    err: None,
                })),
                Err(e) => out.push(PickedFile {
                    id: 0,
                    name: p
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    size: 0,
                    err: Some(e.to_json()),
                }),
            }
        } else if let Ok((id, f)) = state.pick(p) {
            out.push(PickedFile {
                id,
                name: f.name,
                size: f.size,
                err: None,
            });
        }
    }
    out
}

/// System file dialog (`dam`: only `.dam` files; otherwise every single-file format of the readers' registry).
#[tauri::command]
pub(crate) async fn pick_files(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<State>>,
    dam: bool,
) -> Result<Vec<PickedFile>, String> {
    let dlg = dialog::at_desktop(&app);
    let dlg = if dam {
        dlg.add_filter("DAM", &["dam", "DAM"])
    } else {
        let exts = opening::dialog_extensions();
        let refs: Vec<&str> = exts.iter().map(String::as_str).collect();
        dlg.add_filter("Data files", &refs)
    };
    let picked = tauri::async_runtime::spawn_blocking(move || dlg.blocking_pick_files())
        .await
        .map_err(|e| e.to_string())?;
    let paths: Vec<PathBuf> = picked
        .unwrap_or_default()
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .collect();
    crate::recent_cmd::note(&app, &paths, Kind::File);
    Ok(register(&state, paths))
}

/// System folder dialog for a dataset folder (the reference MS2 of the Flow parent card, an Agilent `.D`): every file under it, named by its path
/// from the folder's parent (`x.D/AcqData/MSScan.bin`, as `webkitRelativePath`); empty if the user cancels.
#[tauri::command]
pub(crate) async fn pick_folder(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<State>>,
) -> Result<Vec<PickedFile>, String> {
    let dlg = dialog::at_desktop(&app);
    let picked = tauri::async_runtime::spawn_blocking(move || dlg.blocking_pick_folder())
        .await
        .map_err(|e| e.to_string())?;
    let Some(dir) = picked.and_then(|f| f.into_path().ok()) else {
        return Ok(Vec::new());
    };
    crate::recent_cmd::note(&app, std::slice::from_ref(&dir), Kind::Folder);
    let st = state.inner().clone();
    let files = crate::blocking::blocking(move || st.pick_folder(&dir))
        .await?
        .map_err(|e| e.to_json())?;
    Ok(files
        .into_iter()
        .map(|(id, name, size)| PickedFile {
            id,
            name,
            size,
            err: None,
        })
        .collect())
}

/// Files dropped on the window (the webview gives paths, not `File` objects): only the paths the native drop event noted (`Dropped`), each once.
#[tauri::command]
pub(crate) fn register_paths(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<State>>,
    dropped: tauri::State<'_, Dropped>,
    paths: Vec<String>,
) -> Vec<PickedFile> {
    let paths = dropped.take(paths);
    crate::recent_cmd::note(&app, &paths, Kind::File);
    register(&state, paths)
}

/// The native drop event of any window: its paths are the only ones `register_paths` takes.
pub(crate) fn on_drop(w: &tauri::Window, e: &tauri::WindowEvent) {
    use tauri::Manager;
    if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = e {
        w.state::<Dropped>().note(paths.iter().cloned());
    }
}
