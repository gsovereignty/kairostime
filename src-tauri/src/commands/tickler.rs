//! Tickler Tauri commands — the UI↔tickler seam.
//!
//! `run_sweep` triggers the deterministic daily sweep from the frontend (D-09);
//! `list_someday` / `list_calendar` read the two DISTINCT tickler concerns via
//! their views. The WebView never touches SQL.

use tauri::State;

use crate::commands::AppState;
use crate::harness::tickler;
use crate::store::clock::SystemClock;
use crate::store::views::{CalendarRow, SomedayRow};

/// Run the tickler sweep now (silent resurface of due deferred items, D-07).
/// Returns the ids resurfaced. Uses the real system clock.
#[tauri::command]
pub fn run_sweep(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    tickler::sweep(&state.store, &state.actor, &SystemClock).map_err(|e| e.to_string())
}

/// Read the soft tickler Someday/Maybe view (`v_someday`).
#[tauri::command]
pub fn list_someday(state: State<'_, AppState>) -> Result<Vec<SomedayRow>, String> {
    state.store.list_someday().map_err(|e| e.to_string())
}

/// Read the hard calendar view (`v_calendar`) — distinct from the tickler.
#[tauri::command]
pub fn list_calendar(state: State<'_, AppState>) -> Result<Vec<CalendarRow>, String> {
    state.store.list_calendar().map_err(|e| e.to_string())
}
