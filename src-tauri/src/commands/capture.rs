//! Capture + inbox Tauri commands.
//!
//! `capture_text` invokes the model-free harness write path; `list_inbox`
//! reads the `v_inbox` view via the store. These are the only commands the
//! WebView may call (capability-scoped, T-00-03).

use tauri::State;

use crate::commands::AppState;
use crate::harness::capture;
use crate::store::views::InboxRow;

/// Capture a typed thought. Returns the new item id.
#[tauri::command]
pub fn capture_text(
    state: State<'_, AppState>,
    text: String,
    source: String,
) -> Result<String, String> {
    capture::capture_text(&state.store, &state.actor, &text, &source)
        .map_err(|e| e.to_string())
}

/// Read the inbox (active captures, time-ordered).
#[tauri::command]
pub fn list_inbox(state: State<'_, AppState>) -> Result<Vec<InboxRow>, String> {
    state.store.list_inbox().map_err(|e| e.to_string())
}
