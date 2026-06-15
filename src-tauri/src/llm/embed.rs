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
use crate::store::Store;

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

/// One-shot backfill (D-10): read items, embed each, write ONLY derived vectors.
///
/// Mirrors `harness::tickler::sweep`'s read-set → loop → write-derived shape, but
/// the derived write is a vector into the SEPARATE `vec_items` table — NOT an op
/// against the source item. This driver NEVER emits an op, never mutates a
/// capture, and never touches the op log: the original captures stay immutable
/// (DATA-01 / CAP-03 / D-10 / T-01-08). Each vector is dim-enforced by [`embed`]
/// (D-09 / Pitfall 4) before [`Store::insert_embedding`] (which re-asserts the
/// dim and upserts on `item_id`, so a re-run is safe and idempotent).
///
/// On-device only: embedding flows through the backend's localhost
/// `/v1/embeddings`; no remote path (D-05 / MODEL-06 / T-01-09). One-shot this
/// phase — live on-create hooks and semantic-search querying are Phase 2.
///
/// Returns the number of vectors written. `anyhow::Result` is used at this
/// operator-facing orchestration boundary (PATTERNS Shared Patterns).
pub async fn backfill(store: &Store, backend: &dyn LlmBackend) -> anyhow::Result<usize> {
    let items = store.items_to_embed()?;
    let mut written = 0usize;
    for (item_id, text) in items {
        let vector = embed(backend, &text).await?;
        store.insert_embedding(&item_id, &vector)?;
        written += 1;
    }
    Ok(written)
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

#[cfg(test)]
mod backfill_writes_only_derived {
    use crate::llm::backend::{Availability, ParseOut, RouteOut};
    use crate::llm::embed::backfill;
    use crate::llm::stub::StubBackend;
    use crate::store::ids::{new_actor_id, new_item_id, new_op_id};
    use crate::store::item::Kind;
    use crate::store::oplog::{fixed_ts, Op};
    use crate::store::Store;
    use serde_json::json;

    pub(crate) fn stub() -> StubBackend {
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

    /// Seed `n` captured items, returning their ids.
    pub(crate) fn seed(store: &Store, actor: &str, n: usize) -> Vec<String> {
        let mut ids = Vec::new();
        for i in 0..n {
            let id = new_item_id();
            let op = Op::create_item(
                new_op_id(),
                actor.to_string(),
                store.next_counter(actor).unwrap(),
                fixed_ts(1000 + i as i64),
                id.clone(),
                Kind::Capture,
                "quicktext",
                json!({ "text": format!("thought {i}") }),
            );
            store.apply(&op).unwrap();
            ids.push(id);
        }
        ids
    }

    pub(crate) fn op_log_count(store: &Store) -> i64 {
        let conn = store.conn.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM op_log", [], |r| r.get(0))
            .unwrap()
    }

    pub(crate) fn vec_count(store: &Store) -> i64 {
        let conn = store.conn.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM vec_items", [], |r| r.get(0))
            .unwrap()
    }

    /// The backfill embeds N seeded items and writes N derived vectors into
    /// `vec_items` WITHOUT mutating any capture: the op_log count and the items'
    /// materialized payloads are byte-identical after the run (same immutability
    /// discipline as `capture::original_immutable`), proving derived-only writes
    /// (DATA-01 / CAP-03 / D-10 / T-01-08).
    #[tokio::test]
    async fn backfill_writes_only_derived() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        let ids = seed(&store, &actor, 3);

        // Snapshot the immutable source state BEFORE the backfill.
        let ops_before = op_log_count(&store);
        let items_before: Vec<(String, String, String)> = {
            let conn = store.conn.lock().unwrap();
            let mut stmt = conn
                .prepare("SELECT id, status, payload FROM items ORDER BY id")
                .unwrap();
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })
                .unwrap();
            rows.map(|r| r.unwrap()).collect()
        };

        let written = backfill(&store, &stub()).await.unwrap();
        assert_eq!(written, 3, "one derived vector per seeded item");
        assert_eq!(vec_count(&store), 3, "N vectors land in vec_items");

        // Derived-only: the op log is UNCHANGED — the backfill emitted no op.
        assert_eq!(
            op_log_count(&store),
            ops_before,
            "backfill must emit NO op against any source item (derived-only)"
        );

        // The source captures are byte-identical (immutable).
        let items_after: Vec<(String, String, String)> = {
            let conn = store.conn.lock().unwrap();
            let mut stmt = conn
                .prepare("SELECT id, status, payload FROM items ORDER BY id")
                .unwrap();
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })
                .unwrap();
            rows.map(|r| r.unwrap()).collect()
        };
        assert_eq!(
            items_before, items_after,
            "the original captures must be unchanged after backfill (immutable)"
        );

        // Every seeded item got a vector.
        let conn = store.conn.lock().unwrap();
        for id in &ids {
            let n: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM vec_items WHERE item_id = ?1",
                    rusqlite::params![id],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(n, 1, "each seeded item has exactly one derived vector");
        }
    }
}

#[cfg(test)]
mod backfill_is_idempotent_or_documented {
    use super::backfill_writes_only_derived::*;
    use crate::llm::embed::backfill;
    use crate::store::ids::new_actor_id;
    use crate::store::Store;

    /// Re-running the one-shot backfill does not corrupt the index: vectors
    /// upsert on `item_id` (vec.rs `INSERT OR REPLACE`), so the vector count is
    /// unchanged and nothing panics after a redundant run (D-10).
    #[tokio::test]
    async fn backfill_is_idempotent_or_documented() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        let _ids = seed(&store, &actor, 2);

        let first = backfill(&store, &stub()).await.unwrap();
        assert_eq!(first, 2);
        let after_first = vec_count(&store);

        // Redundant re-run: upserts on item_id, count unchanged, no panic.
        let second = backfill(&store, &stub()).await.unwrap();
        assert_eq!(second, 2, "re-run re-embeds the same set");
        assert_eq!(
            vec_count(&store),
            after_first,
            "re-running the one-shot backfill must not duplicate or corrupt the index"
        );
    }
}
