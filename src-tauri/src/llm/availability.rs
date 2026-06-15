//! Reachability probe + "model returned" transition event (D-17) — PLACEHOLDER.
//!
//! Declared up front by `llm/mod.rs` so this plan owns the module tree; the body
//! (probing the configured backend and emitting the degrade↔ready transition the
//! WebView's quiet "running model-free" indicator reads) lands in Plan 05. The
//! shared [`Availability`](crate::llm::backend::Availability) enum already lives
//! in `backend.rs`; this file will hold the probe + event, not the enum.
