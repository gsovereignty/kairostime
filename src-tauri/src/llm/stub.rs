//! The model-free [`StubBackend`] — the test/dry-run double that keeps the WHOLE
//! suite model-free (RESEARCH; analog of `harness/voice.rs`'s `MockTranscriber`).
//!
//! It implements [`LlmBackend`] by returning constructor-supplied canned outputs:
//! no network, no model, no download. Unlike `MockTranscriber` it is a plain
//! `pub` struct (NOT `#[cfg(test)]`) because Plan 04's eval CLI uses it as a
//! `--stub` dry-run path; it stays cheap and model-free either way. `embed`
//! returns a zero vector of exactly [`EMBED_DIM`] so the dim coupling (D-09) holds
//! even in the stub.

use crate::llm::backend::{Availability, LlmBackend, LlmError, ParseOut, RouteOut, EMBED_DIM};

/// A canned-output [`LlmBackend`] for tests and the eval dry-run. Holds the
/// `ParseOut`/`RouteOut` it will return and the `Availability` it reports.
pub struct StubBackend {
    parse_out: ParseOut,
    route_out: RouteOut,
    availability: Availability,
}

impl StubBackend {
    /// Build a stub returning the supplied canned outputs and availability.
    pub fn new(parse_out: ParseOut, route_out: RouteOut, availability: Availability) -> Self {
        Self {
            parse_out,
            route_out,
            availability,
        }
    }
}

#[async_trait::async_trait]
impl LlmBackend for StubBackend {
    async fn parse(&self, _input: &str) -> Result<ParseOut, LlmError> {
        Ok(self.parse_out.clone())
    }

    async fn clarify_route(&self, _input: &str) -> Result<RouteOut, LlmError> {
        Ok(self.route_out.clone())
    }

    async fn embed(&self, _text: &str) -> Result<Vec<f32>, LlmError> {
        // Zero vector of exactly EMBED_DIM — the stub honours the dim coupling
        // (D-09) so callers asserting the length pass without a live model.
        Ok(vec![0.0f32; EMBED_DIM])
    }

    async fn available(&self) -> Availability {
        self.availability.clone()
    }
}

// Test module named so `cargo test --lib llm::stub::` matches the test paths.
#[cfg(test)]
mod stub {
    use super::*;

    /// The stub returns its canned structured outputs, an EMBED_DIM-length embed
    /// vector, and its configured availability — proving the entire suite can run
    /// model-free (no network, no download).
    #[tokio::test]
    async fn stub_returns_canned() {
        let parse_out = ParseOut {
            kind: "task".to_string(),
            defer_until: Some("2026-06-22".to_string()),
            project_id: Some("proj-1".to_string()),
        };
        let route_out = RouteOut {
            classification: "next_action".to_string(),
            targets: vec!["proj-1".to_string()],
        };
        let stub = StubBackend::new(parse_out.clone(), route_out.clone(), Availability::Reachable);

        assert_eq!(stub.parse("anything").await.unwrap(), parse_out);
        assert_eq!(stub.clarify_route("anything").await.unwrap(), route_out);

        let embedding = stub.embed("anything").await.unwrap();
        assert_eq!(
            embedding.len(),
            EMBED_DIM,
            "stub embed must honour the EMBED_DIM coupling (D-09)"
        );

        assert_eq!(stub.available().await, Availability::Reachable);
    }
}
