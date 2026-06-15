//! Embedding verb + one-shot sqlite-vec backfill writer (D-10) — PLACEHOLDER.
//!
//! Declared up front by `llm/mod.rs` so this plan owns the module tree; the body
//! (calling `/v1/embeddings`, asserting the [`EMBED_DIM`](crate::llm::backend::EMBED_DIM)
//! length, and backfilling the co-located `vec0` table) lands in Plan 03. The
//! `embed` verb itself already exists on the [`LlmBackend`](crate::llm::backend::LlmBackend)
//! trait; this file will hold the standalone backfill driver, not the trait method.
