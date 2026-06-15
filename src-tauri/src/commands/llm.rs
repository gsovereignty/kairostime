//! The UI-readable model-availability command (D-16, MODEL-05).
//!
//! The WebView is a DUMB consumer of the availability flag: it invokes
//! [`availability_status`] to learn whether the model backend is reachable, and
//! separately listens for the transition-only `"model-returned"` event the
//! `lib.rs` probe timer emits. All availability LOGIC lives in Rust
//! (`llm/availability.rs`); this command only reads the managed flag (D-16).
//!
//! Mirrors `commands/capture.rs`: a thin `#[tauri::command]` delegating to a
//! pure, unit-testable helper that reads managed state — so the handler is
//! exercised in `#[cfg(test)]` against the in-process state directly, with no
//! live WebView and no network.

use tauri::State;

use crate::commands::AppState;
use crate::llm::availability::AvailabilityState;
use crate::llm::backend::Availability;

/// Read the current availability flag out of the managed [`AvailabilityState`].
///
/// Factored out of the command body so the read is unit-testable against the
/// managed state directly (mirroring how `commands/capture.rs` exercises its
/// handler). Returns `true` iff the last probe found the backend reachable —
/// the flag the UI reads, NOT a constant.
fn read_reachable(state: &AvailabilityState) -> bool {
    matches!(state.current(), Availability::Reachable)
}

/// Whether the model backend is reachable right now (D-16, MODEL-05).
///
/// The UI reads this to decide whether to light up model-using affordances; when
/// `false` the product stays a plain GTD tool. Delegates to the managed
/// [`AvailabilityState`] — the value reflects the latest low-frequency probe
/// (the `lib.rs` timer), never a hardcoded result.
#[tauri::command]
pub fn availability_status(state: State<'_, AppState>) -> Result<bool, String> {
    let availability = state
        .availability
        .lock()
        .map_err(|_| "availability state poisoned".to_string())?;
    Ok(read_reachable(&availability))
}

#[cfg(test)]
mod llm {
    use super::*;
    use crate::llm::availability::AvailabilityState;
    use crate::llm::backend::Availability;

    /// Given an availability holder whose last-known flag is Reachable, the
    /// command body returns `true`; set Unreachable and it returns `false`. This
    /// proves the UI-readable command reads the MANAGED flag (delegating to
    /// availability.rs), not a constant — exercised against in-process state, no
    /// live WebView, no network (mirrors commands/capture.rs's #[cfg(test)]).
    #[test]
    fn availability_status_returns_managed_flag() {
        let mut holder = AvailabilityState::new();

        // Default flag is Unreachable → the command reads false.
        assert!(
            !read_reachable(&holder),
            "managed flag starts Unreachable → command returns false"
        );

        // Drive the managed flag to Reachable → the command now reads true.
        holder.apply(Availability::Reachable);
        assert!(
            read_reachable(&holder),
            "after the flag flips Reachable the command returns true (reads managed flag)"
        );

        // Degrade back to Unreachable → the command reads false again.
        holder.apply(Availability::Unreachable);
        assert!(
            !read_reachable(&holder),
            "after the flag degrades the command returns false again (not a constant)"
        );
    }
}
