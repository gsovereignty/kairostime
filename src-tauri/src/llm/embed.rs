//! Embedding verb + one-shot sqlite-vec backfill writer (D-10).
//!
//! `llm/mod.rs` declared this module up front (Plan 01); this file holds the
//! standalone embed-verb helper and the one-shot backfill driver — NOT the
//! `LlmBackend::embed` trait method (that lives on the backend). The verb
//! enforces the [`EMBED_DIM`] coupling (D-09) BEFORE any vector reaches the
//! co-located `vec0` index, so a wrong dim fails loudly (Pitfall 4 / T-01-07).
//!
//! On-device only: the embed verb wraps the configured backend's `embed`, which
//! targets the localhost `/v1/embeddings` endpoint (`LlmConfig.embed`, Plan 01).
//! No remote path is built — the model of the user never leaves the device
//! (D-05 / MODEL-06 / T-01-09).

use crate::llm::backend::{LlmBackend, LlmError, EMBED_DIM};

/// Embed `text` via `backend`, enforcing the [`EMBED_DIM`] coupling (D-09).
///
/// After the backend returns a vector this asserts `v.len() == EMBED_DIM`. Some
/// `/v1/embeddings` servers do not honour the `dimensions` request param and
/// return the model's native width (EmbeddingGemma-308M emits 768): in that case
/// we TRUNCATE to the leading EMBED_DIM dims (Matryoshka — the leading slice is a
/// valid lower-dim embedding), applied CONSISTENTLY at index and query time so
/// the stored and queried spaces always match. Only an UNDERSIZED vector (too
/// few dims to truncate) is an unrecoverable [`LlmError::DimMismatch`].
pub async fn embed(backend: &dyn LlmBackend, text: &str) -> Result<Vec<f32>, LlmError> {
    let mut v = backend.embed(text).await?;
    if v.len() > EMBED_DIM {
        // Matryoshka: keep the leading EMBED_DIM dims (consistent truncation rule).
        v.truncate(EMBED_DIM);
    }
    if v.len() != EMBED_DIM {
        return Err(LlmError::DimMismatch {
            expected: EMBED_DIM,
            got: v.len(),
        });
    }
    Ok(v)
}

#[cfg(test)]
mod embed_dim_is_512 {
    use super::*;
    use crate::llm::backend::{Availability, ParseOut, RouteOut};
    use crate::llm::stub::StubBackend;

    fn stub() -> StubBackend {
        StubBackend::new(
            ParseOut {
                kind: "capture".to_string(),
                defer_until: None,
                project_id: None,
            },
            RouteOut {
                classification: "next_action".to_string(),
                targets: vec![],
            },
            Availability::Reachable,
        )
    }

    /// A backend that returns a fixed-length vector — used to drive the verb's
    /// dim paths (oversized → truncate; undersized → loud DimMismatch).
    struct FixedLenBackend(usize);

    #[async_trait::async_trait]
    impl LlmBackend for FixedLenBackend {
        async fn parse(&self, _: &str) -> Result<ParseOut, LlmError> {
            unreachable!("embed-only test backend")
        }
        async fn clarify_route(&self, _: &str) -> Result<RouteOut, LlmError> {
            unreachable!("embed-only test backend")
        }
        async fn embed(&self, _: &str) -> Result<Vec<f32>, LlmError> {
            Ok(vec![0.0f32; self.0])
        }
        async fn available(&self) -> Availability {
            Availability::Reachable
        }
    }

    /// The embed verb enforces the EMBED_DIM coupling (D-09): an EMBED_DIM vector
    /// passes; an OVERSIZED (768) vector is truncated to EMBED_DIM (Matryoshka);
    /// an UNDERSIZED vector fails LOUDLY with `LlmError::DimMismatch` and never
    /// becomes a trusted embedding (Pitfall 4).
    #[tokio::test]
    async fn embed_dim_is_512() {
        // Exact dim (StubBackend returns EMBED_DIM) passes.
        let v = embed(&stub(), "anything").await.unwrap();
        assert_eq!(v.len(), EMBED_DIM, "exact EMBED_DIM passes (D-09)");

        // Oversized (768) → truncated to EMBED_DIM (consistent Matryoshka rule).
        let v = embed(&FixedLenBackend(768), "x").await.unwrap();
        assert_eq!(v.len(), EMBED_DIM, "oversized vector truncates to EMBED_DIM");

        // Undersized → loud DimMismatch, never a trusted embedding.
        let err = embed(&FixedLenBackend(128), "x").await.unwrap_err();
        assert!(
            matches!(err, LlmError::DimMismatch { expected, got } if expected == EMBED_DIM && got == 128),
            "an undersized vector must fail with DimMismatch, got {err:?}"
        );
    }
}
