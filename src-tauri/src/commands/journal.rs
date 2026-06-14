//! Journal Tauri commands — the UI↔journal seam.
//!
//! `write_journal_entry` invokes the model-free harness write path (one
//! provenance-bearing op-log write); `list_journal` reads the `v_journal` view;
//! `todays_journal_prompt` returns the gentle once-a-day prompt via deterministic
//! rotation. The WebView never touches SQL.

use tauri::State;

use crate::commands::AppState;
use crate::harness::journal;
use crate::store::clock::SystemClock;
use crate::store::views::JournalRow;

/// Write a journal entry (verbatim, provenance-stamped). Returns the new id.
#[tauri::command]
pub fn write_journal_entry(state: State<'_, AppState>, text: String) -> Result<String, String> {
    journal::write_entry(&state.store, &state.actor, &SystemClock, &text).map_err(|e| e.to_string())
}

/// Read the journal (re-readable entries, newest first).
#[tauri::command]
pub fn list_journal(state: State<'_, AppState>) -> Result<Vec<JournalRow>, String> {
    state.store.list_journal().map_err(|e| e.to_string())
}

/// Today's gentle journal prompt (deterministic rotation, model-free, D-10/D-11).
#[tauri::command]
pub fn todays_journal_prompt(_state: State<'_, AppState>) -> Result<String, String> {
    Ok(journal::todays_prompt(&SystemClock).to_string())
}
