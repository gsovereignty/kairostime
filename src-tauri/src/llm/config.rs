//! Backend configuration — the proof that "which backend" is PURE DATA (MODEL-01).
//!
//! Backend identity is `{base_url, model, structured_mode, timeout_secs}`; there
//! is NO code branch that picks a backend — swapping MLX↔llama.cpp↔Ollama is a
//! value change in a [`BackendConfig`] (RESEARCH Pattern 1, D-01/D-02/D-03/D-04).
//!
//! Generation and embedding are INDEPENDENT backends behind the same boundary
//! ([`LlmConfig`] holds a separate [`BackendConfig`] for each) so the embed model
//! can live on a different server/port than the chat model (RESEARCH Open
//! Question 1). All defaults are LOCALHOST ONLY with a dummy api key — there is no
//! remote/non-localhost option; the consent-gated remote path is deferred (D-05).
//!
//! On-disk persistence is intentionally NOT built this plan (no config file is
//! read or written yet); when it lands it MUST resolve under the app-data-dir,
//! mirroring `db_path` in `lib.rs`, and MUST NOT persist a real secret (D-05).

use serde::{Deserialize, Serialize};

/// How structured decoding is attached to a request (RESEARCH Pattern 2, D-07).
///
/// Exactly ONE field is set per mode by `build_body` — `grammar` for [`Gbnf`]
/// (llama.cpp only), `response_format` for [`JsonSchema`] (MLX/LM Studio), and
/// NEITHER for [`None`]. Never both: setting `grammar` + `response_format`
/// together trips llama.cpp bugs #11988/#11847.
///
/// [`Gbnf`]: StructuredMode::Gbnf
/// [`JsonSchema`]: StructuredMode::JsonSchema
/// [`None`]: StructuredMode::None
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StructuredMode {
    /// Raw GBNF grammar string on the non-standard `grammar` field (llama.cpp).
    Gbnf,
    /// Standard `response_format: {type: "json_schema", ...}` (MLX / LM Studio).
    JsonSchema,
    /// No structured decoding constraint attached.
    None,
}

/// One backend's identity behind the OpenAI-compatible `/v1` boundary.
///
/// This is the whole of "which backend": the harness only knows the base_url,
/// the model name, how to attach structure, and a timeout. Pointing at a
/// different server (MLX on :1234 vs llama-server on :8080) is a value change
/// here — no code path differs (MODEL-01).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackendConfig {
    /// OpenAI-compatible base URL, e.g. `http://localhost:1234/v1`. LOCALHOST
    /// ONLY this milestone — no public-internet host is permitted (D-05).
    pub base_url: String,
    /// The model id the server exposes (chat model, or an embeddings model).
    pub model: String,
    /// How to attach structured decoding for this backend (D-07).
    pub structured_mode: StructuredMode,
    /// Request timeout in seconds.
    pub timeout_secs: u64,
}

/// The full LLM configuration: generation and embedding are SEPARATE backends.
///
/// They may differ in base_url/model/structured_mode entirely — the embed model
/// (EmbeddingGemma on an `/v1/embeddings`-capable server) is independent of the
/// chat model that runs the structured verbs (RESEARCH Open Question 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlmConfig {
    /// Backend for the structured verbs (`parse`, `clarify_route`).
    pub generate: BackendConfig,
    /// Backend for embeddings — independent of `generate`.
    pub embed: BackendConfig,
}

impl LlmConfig {
    /// The localhost-only default wiring (D-02 MLX path).
    ///
    /// Generation defaults to the MLX/LM Studio server on `:1234` with
    /// `JsonSchema` structured decoding; embeddings default to a localhost
    /// `/v1/embeddings` server running EmbeddingGemma (no structured decoding on
    /// the embed path). Both use localhost only with a dummy api key handled at
    /// the client (D-05) — no real secret lives in config.
    pub fn localhost_default() -> Self {
        Self {
            generate: BackendConfig {
                base_url: "http://localhost:1234/v1".to_string(),
                model: "mlx-community/parse-clarify".to_string(),
                structured_mode: StructuredMode::JsonSchema,
                timeout_secs: 60,
            },
            embed: BackendConfig {
                base_url: "http://localhost:1234/v1".to_string(),
                model: "embeddinggemma-308m-q4".to_string(),
                structured_mode: StructuredMode::None,
                timeout_secs: 60,
            },
        }
    }
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self::localhost_default()
    }
}

// Test module named so `cargo test --lib llm::config::` matches the test paths.
// Model-free: these assert config is pure data; no backend is constructed here.
#[cfg(test)]
mod config {
    use super::*;

    /// "Which backend" is pure data: two distinct configs differ ONLY by value
    /// (base_url/model), with no code branch selecting one over the other —
    /// the heart of MODEL-01. Build an MLX config and a llama.cpp config and
    /// assert they are different values of the SAME type.
    #[test]
    fn backend_is_config_selected() {
        let mlx = BackendConfig {
            base_url: "http://localhost:1234/v1".to_string(),
            model: "mlx-x".to_string(),
            structured_mode: StructuredMode::JsonSchema,
            timeout_secs: 60,
        };
        let llama = BackendConfig {
            base_url: "http://localhost:8080/v1".to_string(),
            model: "llama-y".to_string(),
            structured_mode: StructuredMode::Gbnf,
            timeout_secs: 60,
        };
        // Same type, different values — swapping is data, not a code path.
        assert_ne!(mlx, llama);
        assert_ne!(mlx.base_url, llama.base_url);
        assert_ne!(mlx.model, llama.model);
        // Both are localhost — no remote path exists (D-05).
        assert!(mlx.base_url.contains("localhost"));
        assert!(llama.base_url.contains("localhost"));
    }

    /// The generation backend and the embedding backend are INDEPENDENT values
    /// — they may point at different servers/models (RESEARCH Open Question 1).
    #[test]
    fn embed_has_own_config() {
        let cfg = LlmConfig {
            generate: BackendConfig {
                base_url: "http://localhost:8080/v1".to_string(),
                model: "chat-model".to_string(),
                structured_mode: StructuredMode::Gbnf,
                timeout_secs: 60,
            },
            embed: BackendConfig {
                base_url: "http://localhost:1234/v1".to_string(),
                model: "embeddinggemma-308m-q4".to_string(),
                structured_mode: StructuredMode::None,
                timeout_secs: 30,
            },
        };
        // Independent values: embed can differ from generate in every field.
        assert_ne!(cfg.generate, cfg.embed);
        assert_ne!(cfg.generate.base_url, cfg.embed.base_url);
        assert_ne!(cfg.generate.model, cfg.embed.model);
    }

    /// StructuredMode has EXACTLY the three variants the D-07 single-field guard
    /// depends on: Gbnf, JsonSchema, None — and they are mutually distinct.
    #[test]
    fn structured_mode_variants() {
        let all = [
            StructuredMode::Gbnf,
            StructuredMode::JsonSchema,
            StructuredMode::None,
        ];
        // Exhaustive match — if a variant is added/removed this stops compiling.
        for m in &all {
            match m {
                StructuredMode::Gbnf | StructuredMode::JsonSchema | StructuredMode::None => {}
            }
        }
        assert_ne!(StructuredMode::Gbnf, StructuredMode::JsonSchema);
        assert_ne!(StructuredMode::Gbnf, StructuredMode::None);
        assert_ne!(StructuredMode::JsonSchema, StructuredMode::None);
    }
}
