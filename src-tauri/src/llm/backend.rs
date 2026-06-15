//! The one swappable LLM boundary: the [`LlmBackend`] trait and its verb
//! request/response types (MODEL-01, RESEARCH Pattern 1).
//!
//! This mirrors `harness/voice.rs`'s `Transcriber` trait + `VoiceError`
//! thiserror enum: a single trait abstracts the model, concrete impls
//! ([`OpenAiCompatBackend`](crate::llm::openai_compat::OpenAiCompatBackend) for
//! HTTP, [`StubBackend`](crate::llm::stub::StubBackend) for the model-free test
//! double) implement it. The harness/capture path NEVER imports this module —
//! capture stays model-free (Anti-Pattern 5 / T-01-03).
//!
//! The structured verbs (`parse`, `clarify_route`) are the seams Phases 2/3 will
//! consume; no UI feature wires them this phase (D-18). The verb bodies on the
//! HTTP backend are thin this plan — the decoded-output parsing + jsonschema
//! backstop lands in Plan 02 (`parse`) and Plan 04 (`clarify_route`); the full
//! `embed` body lands in Plan 03.

use serde::{Deserialize, Serialize};

/// The on-device embedding dimension — the SINGLE SOURCE OF TRUTH coupling the
/// migration 0004 `vec0` DDL to the `embed` output assertion (D-09, Pitfall 4).
///
/// EmbeddingGemma-308M emits 768-dim vectors but supports Matryoshka truncation;
/// we standardise on a 512-dim slice consistently across index + query. Any
/// `embed` implementation MUST return a vector of exactly this length, and the
/// future `vec0` virtual-table DDL MUST declare `float[EMBED_DIM]`. Changing this
/// constant is the one edit that re-points both — never hard-code `512` elsewhere.
pub const EMBED_DIM: usize = 512;

/// The structured output of the `parse` verb: a raw capture turned into the
/// fields a clarify/route step needs (RESEARCH Pattern 3 value-accuracy fields).
///
/// Field shapes are deliberately permissive (everything optional bar `kind`)
/// because the gold-fixture scorer (Plan 04 eval) compares field-by-field with
/// normalization, not strict deserialization. This is the typed seam; the live
/// HTTP backend fills it via constrained decoding + a jsonschema backstop (Plan 02).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParseOut {
    /// The item kind the parser inferred (e.g. "capture", "task", "note").
    pub kind: String,
    /// Natural-language deferral resolved to an ISO date, if the input implied one
    /// ("follow up next Monday" → a date). Normalised to ISO at score time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_until: Option<String>,
    /// The project this item belongs to, if the parser linked one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
}

/// How a clarified item is routed within GTD (RESEARCH Pattern 3).
///
/// The classification names the GTD list the router would file the item under;
/// `targets` carries any linked ids (project/area) the route resolved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteOut {
    /// The GTD classification the router chose (e.g. "next_action", "project",
    /// "reference", "someday", "waiting_for"). A plain string so the gold scorer
    /// can do enum-match normalization without coupling to a fixed enum yet.
    pub classification: String,
    /// Resolved link targets (project/area ids) the route attached, if any.
    #[serde(default)]
    pub targets: Vec<String>,
}

/// Whether the configured model backend is reachable right now (D-17).
///
/// Drives graceful degradation: when `Unreachable`, the product stays a plain
/// GTD tool (the morning surface / clarify features simply do not light up).
/// The reachability probe + the "model returned" transition event land in Plan 05
/// (`availability.rs`); this enum is the shared shape both this and the stub use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Availability {
    /// The backend answered a probe — model-using features may run.
    Reachable,
    /// The backend did not answer — degrade to plain GTD.
    Unreachable,
}

/// Errors surfaced by the LLM boundary. Mirrors `VoiceError`'s thiserror shape.
///
/// `anyhow::Result` is reserved for the operator-facing CLI/eval boundary
/// (PATTERNS Shared Patterns); the trait itself returns this typed error so
/// callers can distinguish transport failure from a schema-invalid/dim-mismatched
/// model response (the validate-before-trust boundary, Plan 02 backstop).
#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    /// The HTTP transport / OpenAI-compatible client failed (network, 5xx, etc.).
    #[error("model transport failed: {0}")]
    Transport(#[from] async_openai::error::OpenAIError),
    /// The decoded model output failed schema validation (jsonschema backstop).
    #[error("model output failed schema validation: {0}")]
    SchemaValidation(String),
    /// An embedding came back with the wrong dimensionality (D-09 / Pitfall 4):
    /// the index and query dims must match `EMBED_DIM` exactly.
    #[error("embedding dim mismatch: expected {expected}, got {got}")]
    DimMismatch { expected: usize, got: usize },
}

/// The one swappable model boundary (MODEL-01). Backend identity is pure config
/// (`base_url` + `model` + `structured_mode`); swapping MLX↔llama.cpp↔Ollama is a
/// config change with no code branch. Every model interaction this phase and
/// forever flows through this trait.
#[async_trait::async_trait]
pub trait LlmBackend: Send + Sync {
    /// Turn a raw capture into structured [`ParseOut`] fields (Plan 02 fills the
    /// live decode + jsonschema backstop).
    async fn parse(&self, input: &str) -> Result<ParseOut, LlmError>;

    /// Clarify + route a captured item into a GTD [`RouteOut`] (Plan 04).
    async fn clarify_route(&self, input: &str) -> Result<RouteOut, LlmError>;

    /// Embed `text` into a fixed-dim vector. The returned vector MUST have length
    /// [`EMBED_DIM`] (D-09); the full backend body + sqlite-vec backfill is Plan 03.
    async fn embed(&self, text: &str) -> Result<Vec<f32>, LlmError>;

    /// Probe whether the backend is reachable for graceful degradation (D-17).
    async fn available(&self) -> Availability;
}

// Test module named so `cargo test --lib llm::backend::embed_dim_is_512` matches
// the test path exactly. Model-free: asserts the single-source-of-truth constant.
#[cfg(test)]
mod backend {
    use super::*;

    /// EMBED_DIM is the single source of truth for the embedding dimension that
    /// couples the migration 0004 `vec0` DDL to the `embed` output assert (D-09,
    /// Pitfall 4). Pinning it in a test makes any accidental change a red build.
    #[test]
    fn embed_dim_is_512() {
        assert_eq!(EMBED_DIM, 512, "EMBED_DIM is the single source of truth (D-09)");
    }
}
