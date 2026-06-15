//! Operator-facing benchmark + adoption gate (D-14/D-19) — PLACEHOLDER root.
//!
//! Declared up front by `llm/mod.rs` so this plan owns the module tree; the gate
//! logic (per-verb floor + no-regression vs the incumbent) lands in Plan 04. This
//! root declares the eval submodules so Plan 04 fills their bodies WITHOUT editing
//! any `mod.rs`. The eval runner is operator-facing (a CLI subcommand), never part
//! of the Tauri command surface.

pub mod fixtures;
pub mod score;
pub mod report;
