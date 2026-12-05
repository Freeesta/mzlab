//! The files of the disk the page asks for: the system file dialog, a folder dialog for a dataset folder (an Agilent `.D`), and the files dropped on
//! the window. Each path is registered with the engine (`State::pick`) and the page gets only its number, name and size, never the path.

use std::path::PathBuf;
use std::sync::Arc;

use mzlab_desktop::{dialog, opening, State};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct PickedFile {
    id: u32,
    name: String,
    size: u64,
}

pub(crate) fn register(state: &State, paths: Vec<PathBuf>) -> Vec<PickedFile> {
    paths
        .into_iter()
        .filter_map(|p| {
            let (id, f) = state.pick(p).ok()?;
            Some(PickedFile {
                id,
                name: f.name,
                size: f.size,
            })
        })
        .collect()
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
    let paths = picked
        .unwrap_or_default()
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .collect();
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
    let st = state.inner().clone();
    let files = crate::blocking::blocking(move || st.pick_folder(&dir))
        .await?
        .map_err(|e| e.to_json())?;
    Ok(files
        .into_iter()
        .map(|(id, name, size)| PickedFile { id, name, size })
        .collect())
}

/// Files dropped on the window (the webview gives paths, not `File` objects).
#[tauri::command]
pub(crate) fn register_paths(
    state: tauri::State<'_, Arc<State>>,
    paths: Vec<String>,
) -> Vec<PickedFile> {
    register(&state, paths.into_iter().map(PathBuf::from).collect())
}
