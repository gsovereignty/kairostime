//! sqlite-vec extension registration (D-03).
//!
//! Phase 0 loads the sqlite-vec loadable extension at connection open so the
//! co-located vector column shape lives in the SAME `.db` file. NO `vec0`
//! virtual-table / KNN query is issued in Phase 0 — this only reserves the
//! storage shape so Phase 2 semantic search is additive, not a migration.

/// Register the sqlite-vec loadable extension via the auto-extension hook.
///
/// Uses the verified `asg017/sqlite-vec` build via the `sqlite-vec` crate's
/// auto-extension hook so every connection opened AFTER this call has the
/// vector functions (and the `vec0` virtual-table module) available.
///
/// NOTE: `sqlite3_auto_extension` registers a hook that fires when a connection
/// is *opened* — it does NOT retroactively initialise an already-open handle.
/// Callers MUST therefore register before `Connection::open*` (see `Store::init`),
/// otherwise `vec0` is "no such module" on that connection.
pub fn register() -> Result<(), rusqlite::Error> {
    // SAFETY: sqlite_vec::sqlite3_vec_init points at the statically-linked,
    // pinned asg017 build shipped by the `sqlite-vec` crate (T-00-04).
    unsafe {
        rusqlite::ffi::sqlite3_auto_extension(Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(
                *mut rusqlite::ffi::sqlite3,
                *mut *mut std::os::raw::c_char,
                *const rusqlite::ffi::sqlite3_api_routines,
            ) -> std::os::raw::c_int,
        >(sqlite_vec::sqlite3_vec_init as *const ())));
    }
    Ok(())
}

use rusqlite::params;

use crate::llm::backend::EMBED_DIM;

use super::{Store, StoreError};

impl Store {
    /// Insert (or replace) the DERIVED embedding for `item_id` into `vec_items`.
    ///
    /// The vector is derived data: this writes ONLY to the separate `vec_items`
    /// vec0 table and NEVER mutates the source capture or the op log (D-10 /
    /// DATA-01 / CAP-03 / T-01-08). The length is asserted == [`EMBED_DIM`]
    /// BEFORE the write so a wrong dim fails loudly and never corrupts the index
    /// (D-09 / Pitfall 4 / T-01-07). Re-inserting the same `item_id` upserts
    /// (the PRIMARY KEY makes the one-shot backfill safe to re-run).
    ///
    /// The vector is bound as a little-endian `f32` byte blob — sqlite-vec's
    /// native `FLOAT[N]` input — via a parameterized statement (no string SQL).
    pub fn insert_embedding(&self, item_id: &str, embedding: &[f32]) -> Result<(), StoreError> {
        if embedding.len() != EMBED_DIM {
            return Err(StoreError::DimMismatch {
                expected: EMBED_DIM,
                got: embedding.len(),
            });
        }
        let mut bytes = Vec::with_capacity(embedding.len() * 4);
        for f in embedding {
            bytes.extend_from_slice(&f.to_le_bytes());
        }
        let conn = self.conn.lock().expect("store mutex poisoned");
        // vec0 virtual tables honour neither UPSERT (`ON CONFLICT DO UPDATE`) nor
        // `INSERT OR REPLACE` conflict resolution on the PRIMARY KEY (both raise a
        // UNIQUE-constraint error). Explicit delete-then-insert gives upsert
        // semantics on `item_id`, so re-running the one-shot backfill is safe.
        conn.execute(
            "DELETE FROM vec_items WHERE item_id = ?1",
            params![item_id],
        )?;
        conn.execute(
            "INSERT INTO vec_items (item_id, embedding) VALUES (?1, ?2)",
            params![item_id, bytes],
        )?;
        Ok(())
    }

    /// The set of non-deleted items to embed, as `(item_id, text)` pairs ordered
    /// by `id` (deterministic, mirroring `deferred_due`). This is a READ-ONLY
    /// enumeration over the immutable `items` captures — the backfill consumes it
    /// and writes ONLY derived vectors via [`Store::insert_embedding`], never
    /// mutating a source item (D-10 / DATA-01 / CAP-03). `text` is extracted from
    /// the payload (empty if absent), mirroring the views' `payload_text`.
    pub fn items_to_embed(&self) -> Result<Vec<(String, String)>, StoreError> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, payload FROM items WHERE status != 'deleted' ORDER BY id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, payload) = row?;
            let text = serde_json::from_str::<serde_json::Value>(&payload)
                .ok()
                .and_then(|v| v.get("text").and_then(|t| t.as_str().map(String::from)))
                .unwrap_or_default();
            out.push((id, text));
        }
        Ok(out)
    }
}

// Named so `cargo test --lib store::vec_insert_round_trips` matches the test
// path exactly: the derived-vector insert helper round-trips at EMBED_DIM.
#[cfg(test)]
mod vec_insert_round_trips {
    use super::*;

    /// Inserting a len-EMBED_DIM vector succeeds and the row is readable back
    /// (count == 1); a wrong-dim vector errors with `DimMismatch` and never
    /// reaches the index (D-09 / Pitfall 4).
    #[test]
    fn vec_insert_round_trips() {
        let store = Store::open_in_memory().unwrap();

        // A len-EMBED_DIM vector inserts and reads back.
        let v = vec![0.25f32; EMBED_DIM];
        store.insert_embedding("item-1", &v).unwrap();
        {
            let conn = store.conn.lock().unwrap();
            let n: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM vec_items WHERE item_id = ?1",
                    params!["item-1"],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(n, 1, "the derived vector row is readable back");
        }

        // A wrong-dim vector fails loudly and never lands.
        let wrong = vec![0.0f32; 768];
        let err = store.insert_embedding("item-2", &wrong).unwrap_err();
        assert!(
            matches!(err, StoreError::DimMismatch { expected, got } if expected == EMBED_DIM && got == 768),
            "wrong dim must error with DimMismatch, got {err:?}"
        );
        let conn = store.conn.lock().unwrap();
        let n: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM vec_items WHERE item_id = ?1",
                params!["item-2"],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 0, "a wrong-dim vector must never reach the index");
    }
}
