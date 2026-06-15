//! The OpenAI-compatible HTTP backend (RESEARCH Pattern 1, VERIFIED).
//!
//! `OpenAiCompatBackend` is the real impl of [`LlmBackend`] — the analog of
//! `harness/voice.rs`'s `WhisperTranscriber` (concrete struct holding its config
//! + a `new()` constructor + impl-the-trait), except the backend is HTTP, not a
//! feature-gated in-process model. It talks to ANY OpenAI-compatible `/v1` server
//! (MLX/LM Studio, llama-server, Ollama) — which one is pure config (MODEL-01).
//!
//! The load-bearing piece this plan is [`build_body`]: it attaches structured
//! decoding by selecting EXACTLY ONE field per [`StructuredMode`] — `grammar`
//! (Gbnf, llama.cpp only), `response_format` (JsonSchema, MLX/LM Studio), or
//! NEITHER (None). It NEVER sets both: that trips llama.cpp #11988/#11847 (D-07,
//! T-01-01). The verb bodies here are intentionally thin — the live decoded-output
//! parsing + jsonschema backstop wiring lands in Plan 02 (`parse`) and Plan 04
//! (`clarify_route`); the full `embed` body lands in Plan 03. NO verb is reachable
//! from the capture path (T-01-03).

use async_openai::config::OpenAIConfig;
use async_openai::Client;
use serde_json::{json, Value};

use crate::llm::backend::{Availability, LlmBackend, LlmError, ParseOut, RouteOut, EMBED_DIM};
use crate::llm::config::{BackendConfig, StructuredMode};

/// The OpenAI-compatible HTTP backend. Holds its [`BackendConfig`] and a typed
/// `async-openai` client pointed at the configured localhost `/v1` base.
pub struct OpenAiCompatBackend {
    cfg: BackendConfig,
    // Held now, exercised by the live verb bodies in Plans 02-05 (the verbs are
    // `unimplemented!` placeholders this plan). Allowed-unused so the scaffold
    // builds warning-free until those plans wire the HTTP calls.
    #[allow(dead_code)]
    client: Client<OpenAIConfig>,
}

impl OpenAiCompatBackend {
    /// Construct from config — NO network call happens here (the client is lazy).
    ///
    /// Uses a dummy api key (`"local"`) because local servers require any
    /// non-empty string but no real secret (D-05). The configured `base_url` is
    /// retained on `cfg` so config-selection is observable (MODEL-01).
    pub fn new(cfg: BackendConfig) -> Self {
        let oa = OpenAIConfig::new()
            .with_api_base(&cfg.base_url)
            .with_api_key("local"); // any non-empty string for local servers (D-05)
        Self {
            client: Client::with_config(oa),
            cfg,
        }
    }

    /// The configured base URL (the seam config-selection tests read).
    pub fn base_url(&self) -> &str {
        &self.cfg.base_url
    }
}

/// Build a chat-completions request body, attaching structured decoding by
/// selecting EXACTLY ONE field for the backend's [`StructuredMode`] (D-07).
///
/// * [`StructuredMode::Gbnf`] sets ONLY the non-standard `grammar` field (raw
///   GBNF string) — llama.cpp only.
/// * [`StructuredMode::JsonSchema`] sets ONLY the standard
///   `response_format: {type: "json_schema", json_schema: {schema}}` — MLX /
///   LM Studio / OpenAI-shape.
/// * [`StructuredMode::None`] sets NEITHER.
///
/// It is structurally impossible for this function to set both fields: the match
/// arms are mutually exclusive and only one writes a structured field. This is
/// the D-07 / #11988/#11847 guard, asserted by `structured_mode_sets_one_field`.
pub fn build_body(cfg: &BackendConfig, messages: Value, gbnf: &str, schema: &Value) -> Value {
    let mut body = json!({ "model": cfg.model, "messages": messages });
    match cfg.structured_mode {
        StructuredMode::Gbnf => {
            // llama.cpp ONLY — non-standard grammar field. Never with response_format.
            body["grammar"] = json!(gbnf);
        }
        StructuredMode::JsonSchema => {
            // MLX / LM Studio / OpenAI-shape — standard response_format. Never with grammar.
            body["response_format"] =
                json!({ "type": "json_schema", "json_schema": { "schema": schema } });
        }
        StructuredMode::None => {
            // Neither field — unconstrained decoding.
        }
    }
    body
}

#[async_trait::async_trait]
impl LlmBackend for OpenAiCompatBackend {
    async fn parse(&self, _input: &str) -> Result<ParseOut, LlmError> {
        // Thin this plan: the live constrained decode + jsonschema backstop lands
        // in Plan 02. The trait + build_body field-selection are the seams proven now.
        unimplemented!("live parse decode + jsonschema backstop lands in Plan 02")
    }

    async fn clarify_route(&self, _input: &str) -> Result<RouteOut, LlmError> {
        // Thin this plan: the live route decode lands in Plan 04.
        unimplemented!("live clarify_route decode lands in Plan 04")
    }

    async fn embed(&self, _text: &str) -> Result<Vec<f32>, LlmError> {
        // Thin this plan: the live /v1/embeddings call + sqlite-vec backfill lands
        // in Plan 03. The dim-asserted Vec<f32> signature is the seam proven now.
        unimplemented!("live embed call + EMBED_DIM-asserted vector lands in Plan 03")
    }

    async fn available(&self) -> Availability {
        // Thin this plan: the live reachability probe lands in Plan 05. Default to
        // Unreachable so nothing assumes a model without a real probe (D-17).
        let _ = EMBED_DIM; // referenced so the dim coupling is visible at this seam
        Availability::Unreachable
    }
}

// Test module named so `cargo test --lib llm::openai_compat::` matches the paths.
// Model-free: build_body is pure; new() makes no network call.
#[cfg(test)]
mod openai_compat {
    use super::*;

    fn cfg_with(mode: StructuredMode) -> BackendConfig {
        BackendConfig {
            base_url: "http://localhost:1234/v1".to_string(),
            model: "test-model".to_string(),
            structured_mode: mode,
            timeout_secs: 60,
        }
    }

    /// The D-07 / #11988/#11847 guard, load-bearing: for EVERY StructuredMode,
    /// build_body sets exactly one structured field — Gbnf sets ONLY `grammar`,
    /// JsonSchema sets ONLY `response_format`, None sets NEITHER. Never both.
    #[test]
    fn structured_mode_sets_one_field() {
        let messages = json!([{ "role": "user", "content": "hi" }]);
        let gbnf = "root ::= \"x\"";
        let schema = json!({ "type": "object" });

        let gbnf_body = build_body(&cfg_with(StructuredMode::Gbnf), messages.clone(), gbnf, &schema);
        assert!(gbnf_body.get("grammar").is_some(), "Gbnf must set grammar");
        assert!(
            gbnf_body.get("response_format").is_none(),
            "Gbnf must NOT set response_format (never both, D-07)"
        );

        let js_body =
            build_body(&cfg_with(StructuredMode::JsonSchema), messages.clone(), gbnf, &schema);
        assert!(
            js_body.get("response_format").is_some(),
            "JsonSchema must set response_format"
        );
        assert!(
            js_body.get("grammar").is_none(),
            "JsonSchema must NOT set grammar (never both, D-07)"
        );

        let none_body = build_body(&cfg_with(StructuredMode::None), messages, gbnf, &schema);
        assert!(
            none_body.get("grammar").is_none(),
            "None must NOT set grammar"
        );
        assert!(
            none_body.get("response_format").is_none(),
            "None must NOT set response_format"
        );
    }

    /// The backend constructs from config with NO network, and retains the
    /// configured base_url — config-selection is observable (MODEL-01).
    #[test]
    fn backend_constructs_from_config() {
        let cfg = cfg_with(StructuredMode::JsonSchema);
        let backend = OpenAiCompatBackend::new(cfg);
        assert_eq!(backend.base_url(), "http://localhost:1234/v1");
    }
}
