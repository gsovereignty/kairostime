//! Model-free quick-text capture write path (CAP-03, CAP-04).
//!
//! Capture is one synchronous op-log write with ZERO network and ZERO model.
//! It generates a client id, builds ONE `create_item{kind:capture}` op, applies
//! it, and returns the id instantly. The original payload is never re-written by
//! the capture path (immutability, CAP-03). There is no LLM in Phase 0; this
//! path must never grow one (Anti-Pattern 5).

use serde_json::json;

use crate::store::ids::{new_item_id, new_op_id, ActorId, ItemId};
use crate::store::item::Kind;
use crate::store::oplog::Op;
use crate::store::{Store, StoreError};

/// Maximum capture length. Capture text is untrusted input (V5) and is clamped
/// before it ever reaches the store; over-long input is truncated, not rejected
/// (capture must never fail the user mid-thought).
pub const MAX_CAPTURE_LEN: usize = 10_000;

/// Capture errors. Distinct from store errors so callers can surface a useful
/// message without leaking the capture text (V7).
#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("capture text was empty")]
    Empty,
    #[error("store error")]
    Store(#[from] StoreError),
}

/// Validate and clamp untrusted capture text (V5).
fn clamp(text: &str) -> Result<String, CaptureError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(CaptureError::Empty);
    }
    let clamped: String = trimmed.chars().take(MAX_CAPTURE_LEN).collect();
    Ok(clamped)
}

/// Capture a typed thought into the append-only inbox.
///
/// Synchronous and model-free: one `create_item{kind:capture}` op carrying the
/// verbatim (clamped) text and the provenance `source`. Returns the new item id.
pub fn capture_text(
    store: &Store,
    actor: &ActorId,
    text: &str,
    source: &str,
) -> Result<ItemId, CaptureError> {
    let clamped = clamp(text)?;
    let id = new_item_id();
    let counter = store.next_counter(actor)?;
    let op = Op::create_item(
        new_op_id(),
        actor.clone(),
        counter,
        chrono::Utc::now(),
        id.clone(),
        Kind::Capture,
        source,
        json!({ "text": clamped }),
    );
    store.apply(&op)?;
    // Do NOT log the capture text (V7). Length only, at debug level.
    Ok(id)
}

// Test modules named so the VALIDATION.md filters `capture::original_immutable`
// and `capture::offline_with_process_killed` match the test paths exactly.

#[cfg(test)]
mod original_immutable {
    use super::*;
    use crate::store::ids::new_actor_id;

    /// The original capture payload is never re-written by the capture path;
    /// re-reading returns the verbatim original text (CAP-03).
    #[test]
    fn original_text_is_never_rewritten() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();

        let id = capture_text(&store, &actor, "  remember the milk  ", "quicktext").unwrap();

        // Capture again (a different thought) — must not touch the first item.
        let _ = capture_text(&store, &actor, "second thought", "quicktext").unwrap();

        let conn = store.conn.lock().unwrap();
        let payload: String = conn
            .query_row(
                "SELECT payload FROM items WHERE id = ?1",
                rusqlite::params![id],
                |r| r.get(0),
            )
            .unwrap();
        let v: serde_json::Value = serde_json::from_str(&payload).unwrap();
        assert_eq!(
            v["text"], "remember the milk",
            "original capture text must be stored verbatim (trimmed) and never rewritten"
        );

        // The op log holds exactly one op targeting this item (no re-write).
        let n: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM op_log WHERE target = ?1",
                rusqlite::params![id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1, "capture must emit exactly one op for the item");
    }

    /// Empty / whitespace-only capture is rejected before touching the store.
    #[test]
    fn empty_capture_is_rejected() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        assert!(matches!(
            capture_text(&store, &actor, "   ", "quicktext"),
            Err(CaptureError::Empty)
        ));
    }
}

#[cfg(test)]
mod offline_with_process_killed {
    use super::*;
    use crate::store::ids::new_actor_id;

    /// Capture completes and the item appears in v_inbox with NO sidecar /
    /// model / network process present. The capture path is fully synchronous
    /// and has no external process dependency (CAP-04).
    #[test]
    fn capture_succeeds_with_no_external_process() {
        // There is no model/sidecar/network in Phase 0. This test runs with
        // nothing else running and asserts capture succeeds purely against the
        // local store — proving no outbound process dependency.
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();

        let id = capture_text(&store, &actor, "offline thought", "quicktext").unwrap();

        let inbox = store.list_inbox().unwrap();
        assert_eq!(inbox.len(), 1, "capture must land offline");
        assert_eq!(inbox[0].id, id);
        assert_eq!(inbox[0].text, "offline thought");
    }

    /// The standing exit check (D-17, Pitfall 5 / Anti-Pattern 5): the capture
    /// module must import NOTHING from the model boundary, so capture keeps
    /// working with the model process killed even after the model module exists.
    /// This is a source-level guard — it scans this very file's text for any
    /// model-boundary reference and asserts its absence (T-01-14). If a future
    /// edit wires an LLM call onto the capture path, this test goes red.
    #[test]
    fn capture_path_has_no_llm_dependency() {
        // Embedded at compile time — the exact source of the capture module.
        let src = include_str!("capture.rs");

        // Build the needles by concatenation so that neither this test's text
        // nor a repo-wide grep for the model-boundary import produces a FALSE
        // positive against the guard itself — the needles never appear as
        // literals anywhere in this file.
        let boundary = "llm";
        let crate_path = format!("crate::{boundary}"); // the crate-qualified module
        let use_import = format!("use {crate_path}"); // a direct import of it
        let module_ref = format!("{crate_path}::"); // a crate-qualified path into it
        let bare_ref = format!("{boundary}::"); // any bare path into it

        // Strip THIS test's own body from the scan: the assertion messages
        // mention the boundary by name, but they are not a dependency. We only
        // assert against the production capture code above this fn.
        let production = src
            .split("fn capture_path_has_no_llm_dependency")
            .next()
            .expect("the test fn name splits the source");

        assert!(
            !production.contains(&use_import),
            "capture.rs must not import the model boundary — capture stays model-free (D-17, CAP-04)"
        );
        assert!(
            !production.contains(&module_ref),
            "capture.rs must not reference the model boundary module — no model on the capture path (Anti-Pattern 5)"
        );
        assert!(
            !production.contains(&bare_ref),
            "capture.rs must reference nothing from the model boundary (T-01-14)"
        );
    }
}
