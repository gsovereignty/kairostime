//! Kairostime Tauri harness library.
//!
//! Module layout (locked by SKELETON.md):
//!   * `store`    — the CRDT-ready op-log → materialized-view store.
//!   * `harness`  — deterministic, model-free subsystems (capture; later tickler/journal).
//!   * `llm`      — the one swappable model boundary; a SIBLING of `harness`, never
//!                  imported by it (capture stays model-free, Anti-Pattern 5).
//!   * `commands` — the only UI↔store seam (Tauri commands).
//!
//! The WebView is dumb: it invokes commands and never touches SQL.

pub mod commands;
pub mod harness;
pub mod llm;
pub mod store;

use std::sync::{Arc, Mutex};

use commands::AppState;
use harness::tickler;
use store::clock::{Clock, SystemClock};
use store::ids::new_actor_id;
use store::Store;

/// The OS-global capture hotkey chord (D-05). `CmdOrCtrl+Shift+Space` summons
/// the always-on-top quick-capture popup from anywhere, even with another app
/// focused. Recorded in the SUMMARY so the human-verify step uses the right key.
const CAPTURE_HOTKEY: &str = "CmdOrCtrl+Shift+Space";

/// Run the tickler sweep once per calendar day (D-09 catch-up). Compares the
/// clock's today against the last-swept date held in `state`; sweeps + records
/// the date only when the day has rolled over. The sweep itself is silent
/// (D-07), deterministic, and idempotent, so a redundant call is harmless.
fn sweep_if_new_day(state: &AppState, clock: &dyn Clock) {
    let today = clock.now().format("%Y-%m-%d").to_string();
    {
        let last = state.last_swept.lock().expect("last_swept poisoned");
        if last.as_deref() == Some(today.as_str()) {
            return; // already swept today
        }
    }
    if let Err(e) = tickler::sweep(&state.store, &state.actor, clock) {
        eprintln!("tickler sweep failed: {e}");
        return;
    }
    *state.last_swept.lock().expect("last_swept poisoned") = Some(today);
}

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
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

    tauri::Builder::default()
        .plugin(tauri_plugin_sql::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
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
                last_swept: Mutex::new(None),
            });

            // D-09 trigger 1 — first-open-per-day catch-up: sweep due deferred
            // items silently as soon as the app opens (covers a machine that was
            // off across one or more due dates).
            {
                use tauri::Manager;
                let state = app.state::<AppState>();
                sweep_if_new_day(&state, &SystemClock);
            }

            // D-09 trigger 2 — daily timer: while the app stays open, re-run the
            // sweep periodically so a day-rollover during a long session still
            // resurfaces due items. `sweep_if_new_day` guards against running
            // more than once per calendar day.
            {
                use tauri::Manager;
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    let mut ticker =
                        tokio::time::interval(std::time::Duration::from_secs(60 * 60));
                    loop {
                        ticker.tick().await;
                        let state = handle.state::<AppState>();
                        sweep_if_new_day(&state, &SystemClock);
                    }
                });
            }

            // D-05 — global-hotkey quick-capture popup. Register an OS-global
            // chord that summons the dedicated always-on-top `capture` window
            // even when the main app is not focused. The window is defined in
            // tauri.conf.json (decorations off, hidden at launch, always-on-top).
            //
            // Ordering matters: `show()` → `set_focus()` → `set_always_on_top(true)`.
            // Calling set_always_on_top before show/focus silently no-ops on some
            // platforms (tauri#9439, RESEARCH Pitfall 5).
            {
                use tauri::Manager;
                let shortcut: Shortcut = CAPTURE_HOTKEY
                    .parse()
                    .expect("capture hotkey chord must parse");
                app.global_shortcut()
                    .on_shortcut(shortcut, |app, _sc, _ev| {
                        if let Some(win) = app.get_webview_window("capture") {
                            let _ = win.show();
                            let _ = win.set_focus();
                            let _ = win.set_always_on_top(true); // AFTER show+focus (#9439)
                        }
                    })?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::capture::capture_text,
            commands::capture::list_inbox,
            commands::tickler::run_sweep,
            commands::tickler::list_someday,
            commands::tickler::list_calendar,
            commands::voice::capture_voice,
            commands::journal::write_journal_entry,
            commands::journal::list_journal,
            commands::journal::todays_journal_prompt,
        ])
        .run(tauri::generate_context!())
        .expect("error while running kairostime");
}
