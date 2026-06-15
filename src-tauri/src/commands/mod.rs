//! The Tauri command surface — the ONLY UI↔store seam.
//!
//! The WebView never touches SQL; it invokes these commands. State (the open
//! store + this device's actor id) is held in Tauri's managed state.

pub mod capture;
pub mod journal;
pub mod llm;
pub mod tickler;
pub mod voice;

use std::sync::{Arc, Mutex};

use crate::llm::availability::AvailabilityState;
use crate::llm::backend::LlmBackend;
use crate::store::ids::ActorId;
use crate::store::Store;

/// Application state shared with every command handler.
pub struct AppState {
    pub store: Arc<Store>,
    pub actor: ActorId,
    /// The last date (ISO `%Y-%m-%d`) the tickler swept, for first-open-per-day
    /// catch-up (D-09). In-memory local bookkeeping; not synced item data.
    pub last_swept: Mutex<Option<String>>,
    /// The last-known model reachability flag (D-16, MODEL-05). Updated by the
    /// low-frequency probe timer in `lib.rs`; read by `commands::llm::availability_status`.
    /// In-memory only — never persisted, never synced.
    pub availability: Mutex<AvailabilityState>,
    /// The model boundary the availability timer probes (D-17). Held behind the
    /// trait so backend identity stays pure config (MODEL-01); never reachable
    /// from the capture path (Anti-Pattern 5 / T-01-14).
    pub backend: Arc<dyn LlmBackend>,
}
