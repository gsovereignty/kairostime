//! The Tauri command surface — the ONLY UI↔store seam.
//!
//! The WebView never touches SQL; it invokes these commands. State (the open
//! store + this device's actor id) is held in Tauri's managed state.

pub mod capture;

use std::sync::Arc;

use crate::store::ids::ActorId;
use crate::store::Store;

/// Application state shared with every command handler.
pub struct AppState {
    pub store: Arc<Store>,
    pub actor: ActorId,
}
