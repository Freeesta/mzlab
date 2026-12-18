//! «Install from file…» of the Libraries window (LIB-OFFLINE-ZIP): the user picks `mzLab-libraries-<version>.zip` in the system dialog (the path never comes from
//! the page) and `download::install_zip` installs its packages with the same checks as a download. Progress goes out as `lib-progress` like a download.

use std::sync::Arc;

use mzlab_desktop::{dialog, download, State};
use tauri::Emitter;

#[tauri::command]
pub(crate) async fn lib_install_zip(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<State>>,
    cancel: tauri::State<'_, crate::Cancel>,
) -> Result<String, String> {
    let dlg = dialog::at_desktop(&app).add_filter("mzLab libraries", &["zip"]);
    let picked = tauri::async_runtime::spawn_blocking(move || dlg.blocking_pick_file())
        .await
        .map_err(|e| e.to_string())?;
    let Some(path) = picked.and_then(|f| f.into_path().ok()) else {
        return Ok(serde_json::json!({"status": "ok", "done": [], "cancelled": true}).to_string());
    };
    let (st, flag) = (state.inner().clone(), cancel.0.clone());
    flag.store(false, std::sync::atomic::Ordering::Relaxed);
    tauri::async_runtime::spawn_blocking(move || {
        match download::install_zip(&st.libs, &path, &flag, &mut |p| {
            let _ = app.emit("lib-progress", p);
        }) {
            Ok((done, sha)) => {
                serde_json::json!({"status": "ok", "done": done, "zip_sha256": sha}).to_string()
            }
            Err(e) => e.to_json(),
        }
    })
    .await
    .map_err(|e| e.to_string())
}
