//! Kairostime Tauri harness library.
//!
//! Module layout (locked by SKELETON.md):
//!   * `store`    — the CRDT-ready op-log → materialized-view store.
//!   * `harness`  — deterministic, model-free subsystems (capture; later tickler/journal).
//!   * `commands` — the only UI↔store seam (Tauri commands).
//!
//! The WebView is dumb: it invokes commands and never touches SQL.

pub mod commands;
pub mod harness;
pub mod store;

use std::sync::Arc;

use commands::AppState;
use store::ids::new_actor_id;
use store::Store;

/// Resolve the on-disk DB path inside the app data dir, falling back to the
/// current directory if resolution fails (dev convenience).
fn db_path(app: &tauri::App) -> String {
    use tauri::Manager;
    match app.path().app_data_dir() {
        Ok(dir) => {
            let _ = std::fs::create_dir_all(&dir);
            dir.join("kairostime.db").to_string_lossy().into_owned()
        }
        Err(_) => "kairostime.db".to_string(),
    }
}

/// Build and run the Tauri application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_sql::Builder::default().build())
        .setup(|app| {
            use tauri::Manager;
            let path = db_path(app);
            let store = Store::open(&path)?;
            // Phase 0: a single local actor. A future milestone persists a
            // stable per-device actor id; for now a fresh id per launch is
            // sufficient because counters are sourced from the op log.
            let actor = new_actor_id();
            app.manage(AppState {
                store: Arc::new(store),
                actor,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::capture::capture_text,
            commands::capture::list_inbox,
        ])
        .run(tauri::generate_context!())
        .expect("error while running kairostime");
}
