//! The deterministic harness: offline-always subsystems built on the store.
//!
//! Phase 0 ships the model-free capture write path. Later phases add the
//! tickler sweep and journal here. The harness owns all store access; the
//! WebView reaches it only through Tauri commands.

pub mod capture;
pub mod journal;
pub mod tickler;
pub mod voice;
