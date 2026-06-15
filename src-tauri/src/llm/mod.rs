//! The one swappable LLM boundary (Phase 1, MODEL-01/MODEL-03) — a sibling of
//! `harness/`, NEVER imported by it (capture stays model-free, Anti-Pattern 5).
//!
//! This module root OWNS and declares the COMPLETE `llm/` submodule tree up front
//! — including the still-empty `embed`/`availability`/`eval` placeholders — so the
//! Wave-2/Wave-3 plans (02–05) can fill in their file bodies WITHOUT re-editing
//! any `mod.rs`. Those declarations are this plan's exclusive ownership; keeping
//! the tree fixed is what makes the later plans parallel-safe and conflict-free.
//!
//! Module map:
//!   * `backend`      — the `LlmBackend` trait + verb req/resp types + `EMBED_DIM`.
//!   * `config`       — `BackendConfig`/`StructuredMode`/`LlmConfig` (backend = data).
//!   * `openai_compat`— the HTTP impl (`async-openai`) + `build_body` field selection.
//!   * `stub`         — the model-free `StubBackend` test/dry-run double.
//!   * `embed`        — embed verb + sqlite-vec backfill (PLACEHOLDER; Plan 03).
//!   * `availability` — reachability probe + transition event (PLACEHOLDER; Plan 05).
//!   * `eval`         — operator-facing benchmark/gate (PLACEHOLDER; Plan 04).

pub mod backend;
pub mod config;
pub mod openai_compat;
pub mod stub;
pub mod embed;
pub mod availability;
pub mod eval;
