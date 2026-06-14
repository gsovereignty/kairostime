//! The Tauri command surface — the ONLY UI↔store seam.
//!
//! The WebView never touches SQL; it invokes these commands. State (the open
//! store + this device's actor id) is held in Tauri's managed state.

pub mod capture;
pub mod journal;
pub mod tickler;
pub mod voice;

use std::sync::{Arc, Mutex};

use crate::store::ids::ActorId;
use crate::store::Store;

/// Application state shared with every command handler.
pub struct AppState {
    pub store: Arc<Store>,
    pub actor: ActorId,
    /// The last date (ISO `%Y-%m-%d`) the tickler swept, for first-open-per-day
    /// catch-up (D-09). In-memory local bookkeeping; not synced item data.
    pub last_swept: Mutex<Option<String>>,
}
