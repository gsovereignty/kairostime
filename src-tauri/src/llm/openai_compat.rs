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

/// The GBNF grammar constraining `parse`-verb output, embedded at compile time
/// (mirrors `store/mod.rs`'s `include_str!` migration-embedding convention so the
/// asset is CI-deterministic and ships inside the binary — no runtime file read).
pub(crate) const PARSE_GBNF: &str = include_str!("grammars/parse.gbnf");

/// The JSON Schema mirroring [`PARSE_GBNF`], embedded at compile time. This is the
/// D-07 backstop the decode path validates every parse output against before trust.
pub(crate) const PARSE_SCHEMA_JSON: &str = include_str!("grammars/parse.schema.json");

/// The GBNF grammar constraining `clarify_route`-verb output, embedded at compile
/// time (mirrors [`PARSE_GBNF`]). Structure-only (Pitfall 1); the route schema is
/// the source of truth this grammar mirrors.
pub(crate) const CLARIFY_ROUTE_GBNF: &str = include_str!("grammars/clarify_route.gbnf");

/// The JSON Schema mirroring [`CLARIFY_ROUTE_GBNF`], embedded at compile time. The
/// D-07 backstop every decoded clarify_route output is validated against before trust.
pub(crate) const CLARIFY_ROUTE_SCHEMA_JSON: &str = include_str!("grammars/clarify_route.schema.json");

/// The parse schema parsed once into a [`Value`] for the [`validate_against_schema`]
/// backstop. Parsing the embedded asset cannot fail at runtime (it is a checked-in,
/// valid Draft 2020-12 schema), so an `expect` here is a compile-asset invariant.
pub(crate) fn parse_schema() -> Value {
    serde_json::from_str(PARSE_SCHEMA_JSON)
        .expect("embedded parse.schema.json is valid JSON (compile-asset invariant)")
}

/// The clarify_route schema parsed once into a [`Value`] for the
/// [`validate_against_schema`] backstop (mirrors [`parse_schema`]). The embedded
/// asset is a checked-in valid Draft 2020-12 schema, so the `expect` is a
/// compile-asset invariant.
pub(crate) fn clarify_route_schema() -> Value {
    serde_json::from_str(CLARIFY_ROUTE_SCHEMA_JSON)
        .expect("embedded clarify_route.schema.json is valid JSON (compile-asset invariant)")
}

/// Reusable jsonschema backstop (D-07 defense-in-depth): validate an untrusted
/// decoded-model `raw` JSON string against `schema` BEFORE it is trusted, mirroring
/// `harness/capture.rs`'s "validate untrusted INPUT before trust" — here we validate
/// untrusted model OUTPUT. Returns the parsed [`Value`] on success, or
/// [`LlmError::SchemaValidation`] when the JSON is malformed OR schema-violating.
///
/// Plan 04 reuses this for `clarify_route` against the route schema — hence
/// schema-parameterized, not parse-specific.
// Exercised by the parse decode path + tests now, and by Plan 04's clarify_route
// reuse; the live HTTP verb body (later wave) is its non-test caller. Allowed-unused
// so the scaffold builds warning-free until that body wires the POST.
#[allow(dead_code)]
pub(crate) fn validate_against_schema(raw: &str, schema: &Value) -> Result<Value, LlmError> {
    let instance: Value = serde_json::from_str(raw)
        .map_err(|e| LlmError::SchemaValidation(format!("decoded output is not valid JSON: {e}")))?;
    let validator = jsonschema::validator_for(schema)
        .map_err(|e| LlmError::SchemaValidation(format!("invalid schema: {e}")))?;
    if let Err(err) = validator.validate(&instance) {
        return Err(LlmError::SchemaValidation(format!(
            "decoded output violates schema at {}: {}",
            err.instance_path(), err
        )));
    }
    Ok(instance)
}

/// Decode a raw parse-verb model response into a trusted [`ParseOut`]: validate the
/// raw JSON against the embedded parse schema FIRST (the D-07 backstop), THEN
/// deserialize. Schema-violating output is rejected as [`LlmError::SchemaValidation`]
/// and NEVER becomes a `ParseOut` (T-01-04). The live HTTP `parse` body (Plan 02+)
/// feeds the model's raw text through here before returning it to any caller.
// Exercised by the decode tests now; the live `parse` verb body (later wave) is its
// non-test caller. Allowed-unused so the scaffold builds warning-free until then.
#[allow(dead_code)]
pub(crate) fn decode_parse(raw: &str) -> Result<ParseOut, LlmError> {
    let validated = validate_against_schema(raw, &parse_schema())?;
    serde_json::from_value(validated)
        .map_err(|e| LlmError::SchemaValidation(format!("validated JSON is not a ParseOut: {e}")))
}

/// Decode a raw clarify_route-verb model response into a trusted [`RouteOut`]:
/// validate the raw JSON against the embedded clarify_route schema FIRST (the D-07
/// backstop), THEN deserialize. Schema-violating output is rejected as
/// [`LlmError::SchemaValidation`] and NEVER becomes a `RouteOut` (T-01-10). Mirrors
/// [`decode_parse`] exactly — same validate-BEFORE-deserialize contract, reusing the
/// schema-parameterized [`validate_against_schema`] backstop (Plan 02 D-07).
// Exercised by the decode tests now; the live `clarify_route` verb body (later wave)
// is its non-test caller. Allowed-unused so the scaffold builds warning-free.
#[allow(dead_code)]
pub(crate) fn decode_route(raw: &str) -> Result<RouteOut, LlmError> {
    let validated = validate_against_schema(raw, &clarify_route_schema())?;
    serde_json::from_value(validated)
        .map_err(|e| LlmError::SchemaValidation(format!("validated JSON is not a RouteOut: {e}")))
}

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
    async fn parse(&self, input: &str) -> Result<ParseOut, LlmError> {
        // Attach the per-verb structured decoder by selecting EXACTLY ONE field
        // (grammar XOR response_format, never both — D-07) via build_body, using
        // the embedded parse grammar + mirrored schema.
        let messages = json!([{ "role": "user", "content": input }]);
        let _body = build_body(&self.cfg, messages, PARSE_GBNF, &parse_schema());
        // The live `/v1/chat/completions` POST that sends `_body` and reads the raw
        // assistant text lands in a later wave; the seam proven now is the decode
        // contract: every raw model response flows through `decode_parse`, which
        // validates against the schema (D-07 backstop) BEFORE deserializing into a
        // trusted ParseOut. No network call this plan (suite stays model-free).
        unimplemented!("live /v1 POST lands later; raw output decodes via decode_parse (validate-then-deserialize)")
    }

    async fn clarify_route(&self, input: &str) -> Result<RouteOut, LlmError> {
        // Attach the per-verb structured decoder by selecting EXACTLY ONE field
        // (grammar XOR response_format, never both — D-07) via build_body, using
        // the embedded clarify_route grammar + mirrored schema (mirrors `parse`).
        let messages = json!([{ "role": "user", "content": input }]);
        let _body = build_body(&self.cfg, messages, CLARIFY_ROUTE_GBNF, &clarify_route_schema());
        // The live `/v1/chat/completions` POST that sends `_body` and reads the raw
        // assistant text lands in a later wave; the seam proven now is the decode
        // contract: every raw model response flows through `decode_route`, which
        // validates against the schema (D-07 backstop) BEFORE deserializing into a
        // trusted RouteOut. No network call this plan (suite stays model-free).
        unimplemented!("live /v1 POST lands later; raw output decodes via decode_route (validate-then-deserialize)")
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

    /// D-07 backstop, load-bearing: a schema-VIOLATING decoded output (a `kind`
    /// outside the allowed enum, and separately a non-ISO `defer_until`) is
    /// REJECTED as an LlmError — never silently accepted as a trusted ParseOut.
    #[test]
    fn schema_backstop_rejects_invalid() {
        // `kind` outside the enum → rejected.
        let bad_kind = r#"{ "kind": "wormhole", "defer_until": null, "project_id": null }"#;
        let err = decode_parse(bad_kind).expect_err("kind outside enum must be rejected");
        assert!(
            matches!(err, LlmError::SchemaValidation(_)),
            "expected SchemaValidation, got {err:?}"
        );

        // Non-ISO `defer_until` (free text instead of YYYY-MM-DD) → rejected by the
        // shape pattern even though it is structurally a JSON string (T-01-05: valid
        // JSON that LOOKS plausible must still fail the schema).
        let bad_date = r#"{ "kind": "task", "defer_until": "next monday", "project_id": null }"#;
        let err = decode_parse(bad_date).expect_err("non-ISO defer_until must be rejected");
        assert!(
            matches!(err, LlmError::SchemaValidation(_)),
            "expected SchemaValidation, got {err:?}"
        );

        // Malformed (non-JSON) raw output → rejected, never deserialized.
        let not_json = r#"{ "kind": "task", "#;
        let err = decode_parse(not_json).expect_err("malformed JSON must be rejected");
        assert!(matches!(err, LlmError::SchemaValidation(_)));
    }

    /// A well-formed candidate passes the backstop and deserializes into ParseOut;
    /// the validate-BEFORE-deserialize ordering is the proven contract (D-07).
    #[test]
    fn parse_decode_validates_then_deserializes() {
        // Well-formed: valid kind, ISO date, linked project → trusted ParseOut.
        let good = r#"{ "kind": "task", "defer_until": "2026-06-22", "project_id": "proj-7" }"#;
        let out = decode_parse(good).expect("well-formed output passes the backstop");
        assert_eq!(out.kind, "task");
        assert_eq!(out.defer_until.as_deref(), Some("2026-06-22"));
        assert_eq!(out.project_id.as_deref(), Some("proj-7"));

        // Well-formed null-defer note → still trusted.
        let good_null = r#"{ "kind": "note", "defer_until": null, "project_id": null }"#;
        let out = decode_parse(good_null).expect("null-defer output passes the backstop");
        assert_eq!(out.kind, "note");
        assert!(out.defer_until.is_none());
        assert!(out.project_id.is_none());

        // A malformed candidate is rejected BEFORE becoming a ParseOut.
        let malformed = r#"{ "kind": 42 }"#; // kind must be a string in the enum
        assert!(decode_parse(malformed).is_err(), "malformed candidate must not become a ParseOut");
    }

    /// D-07 backstop for the route verb (T-01-10), load-bearing: a clarify_route
    /// decoded output is jsonschema-validated against clarify_route.schema.json
    /// BEFORE deserializing into a trusted RouteOut. A well-formed candidate passes
    /// (validate-BEFORE-deserialize); a schema-violating payload (classification
    /// outside the enum; targets carrying a non-string) is REJECTED as an LlmError
    /// and NEVER becomes a RouteOut — the same discipline as `parse`.
    #[test]
    fn route_decode_validates_then_deserializes() {
        // Well-formed: valid classification + resolved target → trusted RouteOut.
        let good = r#"{ "classification": "next_action", "targets": ["launch"] }"#;
        let out = decode_route(good).expect("well-formed route output passes the backstop");
        assert_eq!(out.classification, "next_action");
        assert_eq!(out.targets, vec!["launch".to_string()]);

        // Well-formed empty-targets case → still trusted.
        let good_empty = r#"{ "classification": "reference", "targets": [] }"#;
        let out = decode_route(good_empty).expect("empty-targets route output passes the backstop");
        assert_eq!(out.classification, "reference");
        assert!(out.targets.is_empty());

        // `classification` outside the enum → rejected (T-01-10: a plausible-looking
        // JSON with a wrong route value must still fail the schema).
        let bad_class = r#"{ "classification": "teleport", "targets": [] }"#;
        let err = decode_route(bad_class).expect_err("classification outside enum must be rejected");
        assert!(
            matches!(err, LlmError::SchemaValidation(_)),
            "expected SchemaValidation, got {err:?}"
        );

        // `targets` carrying a non-string element → rejected by the items schema.
        let bad_targets = r#"{ "classification": "project", "targets": [42] }"#;
        let err = decode_route(bad_targets).expect_err("non-string target must be rejected");
        assert!(
            matches!(err, LlmError::SchemaValidation(_)),
            "expected SchemaValidation, got {err:?}"
        );

        // Malformed (non-JSON) raw output → rejected, never deserialized.
        let not_json = r#"{ "classification": "project", "#;
        let err = decode_route(not_json).expect_err("malformed JSON must be rejected");
        assert!(matches!(err, LlmError::SchemaValidation(_)));
    }
}
