//! Reachability probe + "model returned" transition event (D-17, MODEL-05).
//!
//! Graceful degradation seam: a low-frequency probe reports whether the model
//! backend is reachable, and a transition-only event tells the WebView the
//! moment the model comes back. This mirrors `lib.rs`'s `sweep_if_new_day`
//! tickler timer — a guarded "act only on change" loop, never a tight poll
//! (RESEARCH Pattern 4, T-01-13).
//!
//! The actual `app_handle.emit("model-returned", ())` lives in the `lib.rs`
//! wiring (Plan 05 Task 3) so this module stays unit-testable with a test-double
//! sink — no live Tauri app, no network. The shared
//! [`Availability`](crate::llm::backend::Availability) enum already lives in
//! `backend.rs`; this file holds the probe + transition logic, not the enum.

use crate::llm::backend::{Availability, LlmBackend};

/// The single transition the WebView cares about: the model became reachable
/// after having been unreachable (D-17). Emitting only this — never on every
/// probe — is what keeps the indicator quiet and avoids busy polling (D-15).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The backend transitioned Unreachable → Reachable. The WebView re-lights
    /// any model-using affordances. Carried over the wire as `"model-returned"`.
    ModelReturned,
}

/// The wire name of the [`Event::ModelReturned`] Tauri event the UI listens for.
/// Single source of truth so the `lib.rs` emit and the WebView `listen` agree.
pub const MODEL_RETURNED_EVENT: &str = "model-returned";

/// Pure transition function (RESEARCH Pattern 4, lines 316-321): returns
/// `Some(Event::ModelReturned)` ONLY on the Unreachable → Reachable edge, and
/// `None` for every other (last, new) pair — including no-change and the
/// Reachable → Unreachable degrade (which updates the flag but emits nothing).
///
/// Unit-testable without a live Tauri app or network — this is the heart of the
/// "emit only on transition, no polling" contract.
pub fn transition(last: Availability, new: Availability) -> Option<Event> {
    match (last, new) {
        (Availability::Unreachable, Availability::Reachable) => Some(Event::ModelReturned),
        // Reachable→Reachable, Unreachable→Unreachable, Reachable→Unreachable:
        // the flag may change but no "model-returned" event is emitted.
        _ => None,
    }
}

/// Probe the backend's reachability via the trait's `available()` verb. A cheap
/// reachability check that crosses to the localhost model server — it MUST never
/// sit on the capture hot path (T-01-13/T-01-14); only the low-frequency timer
/// in `lib.rs` calls it.
pub async fn probe(backend: &dyn LlmBackend) -> Availability {
    backend.available().await
}

/// Holds the last-known availability and drives transition emission.
///
/// `apply` folds a fresh probe result into the held state, returning the
/// [`Event`] (if any) the caller should emit. The caller (the `lib.rs` timer)
/// performs the actual `app_handle.emit(...)`, so this struct is fully
/// unit-testable with a plain in-memory call — no Tauri, no network.
#[derive(Debug)]
pub struct AvailabilityState {
    last: Availability,
}

impl AvailabilityState {
    /// Start Unreachable so nothing assumes a model is present before the first
    /// successful probe (mirrors the `available()` default in Plan 01).
    pub fn new() -> Self {
        Self {
            last: Availability::Unreachable,
        }
    }

    /// The current (last-probed) availability — what the UI-readable command
    /// returns (Plan 05 Task 3).
    pub fn current(&self) -> Availability {
        self.last.clone()
    }

    /// Fold a fresh probe result into the held flag. Returns the transition
    /// [`Event`] to emit (only on Unreachable → Reachable), or `None` otherwise.
    /// Always updates the held flag to `new`, including on the degrade edge.
    pub fn apply(&mut self, new: Availability) -> Option<Event> {
        let event = transition(self.last.clone(), new.clone());
        self.last = new;
        event
    }
}

impl Default for AvailabilityState {
    fn default() -> Self {
        Self::new()
    }
}

/// Apply a probe result to `state` and emit `"model-returned"` through `sink`
/// ONLY on the Unreachable → Reachable transition. The `sink` is the test-double
/// seam: `lib.rs` passes a closure doing `app_handle.emit(MODEL_RETURNED_EVENT,
/// ())`, while tests pass a counter — so the emit-only-on-transition rule is
/// proven with no live Tauri app and no network.
pub fn drive<S: FnMut(Event)>(state: &mut AvailabilityState, new: Availability, sink: &mut S) {
    if let Some(event) = state.apply(new) {
        sink(event);
    }
}

#[cfg(test)]
mod availability {
    use super::*;

    /// A state machine fed (Unreachable→Reachable) signals exactly one
    /// "model-returned" emission via the test-double sink; (Reachable→Reachable)
    /// and (Unreachable→Unreachable) signal ZERO; (Reachable→Unreachable) updates
    /// the flag but emits nothing. No live Tauri app, no network (D-17, MODEL-05).
    #[test]
    fn emits_on_transition_only() {
        use std::cell::RefCell;

        // Test-double emit sink: a RefCell so the FnMut sink borrows it
        // immutably while still recording each "model-returned" emission —
        // no live Tauri app, no network.
        let emits: RefCell<Vec<Event>> = RefCell::new(Vec::new());
        let mut sink = |e: Event| emits.borrow_mut().push(e);

        let mut state = AvailabilityState::new();
        assert_eq!(
            state.current(),
            Availability::Unreachable,
            "starts Unreachable so nothing assumes a model before the first probe"
        );

        // Unreachable → Unreachable: no change, ZERO emits.
        drive(&mut state, Availability::Unreachable, &mut sink);
        assert_eq!(emits.borrow().len(), 0, "no emit when staying Unreachable");

        // Unreachable → Reachable: exactly ONE "model-returned" emit.
        drive(&mut state, Availability::Reachable, &mut sink);
        assert_eq!(
            emits.borrow().len(),
            1,
            "exactly one emit on Unreachable→Reachable"
        );
        assert_eq!(emits.borrow()[0], Event::ModelReturned);
        assert_eq!(state.current(), Availability::Reachable);

        // Reachable → Reachable: no change, ZERO additional emits.
        drive(&mut state, Availability::Reachable, &mut sink);
        assert_eq!(emits.borrow().len(), 1, "no emit when staying Reachable");

        // Reachable → Unreachable: degrade updates the flag, emits NOTHING.
        drive(&mut state, Availability::Unreachable, &mut sink);
        assert_eq!(
            emits.borrow().len(),
            1,
            "the degrade edge emits no model-returned"
        );
        assert_eq!(
            state.current(),
            Availability::Unreachable,
            "the flag still updates on the degrade edge"
        );

        // Unreachable → Reachable again: a NEW transition, one more emit.
        drive(&mut state, Availability::Reachable, &mut sink);
        assert_eq!(emits.borrow().len(), 2, "a fresh recovery emits again");
    }

    /// The pure `transition` function returns Some only on the recovery edge.
    #[test]
    fn transition_is_pure_and_edge_only() {
        assert_eq!(
            transition(Availability::Unreachable, Availability::Reachable),
            Some(Event::ModelReturned)
        );
        assert_eq!(
            transition(Availability::Reachable, Availability::Reachable),
            None
        );
        assert_eq!(
            transition(Availability::Unreachable, Availability::Unreachable),
            None
        );
        assert_eq!(
            transition(Availability::Reachable, Availability::Unreachable),
            None,
            "the degrade edge emits no model-returned"
        );
    }
}
