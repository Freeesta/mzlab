//! Runs file work (a copy of GBs, a walk of a folder) off the async runtime, so a Tauri command that does it never blocks the window.

/// `f` on a thread of the blocking pool; a panic of `f` becomes an `Err` text.
pub async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())
}
