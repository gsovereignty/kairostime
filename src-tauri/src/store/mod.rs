//! The CRDT-ready store.
//!
//! Every mutation flows through an append-only `(actor, counter)` op log
//! (`oplog`) folded by a single-actor LWW reducer into the `items` materialized
//! table. GTD lists are SQL views over `items` (`views`). Client-generated
//! UUIDv7 ids and per-actor monotonic counters live in `ids`. The sqlite-vec
//! loadable extension is registered at connection open (`vec`) to reserve the
//! co-located vector column shape — no vector query exists in Phase 0.
//!
//! The store owns its own `rusqlite` connection so it can load the sqlite-vec
//! extension; the WebView never touches SQL (all access is via Tauri commands).

pub mod clock;
pub mod ids;
pub mod item;
pub mod oplog;
pub mod vec;
pub mod views;

// Behavioural test modules. Named so the VALIDATION.md filter strings
// (`store::tombstone`, `store::oplog_idempotent`,
// `store::two_replica_merge_converges`) match the test paths exactly.
#[cfg(test)]
mod tombstone;
#[cfg(test)]
mod oplog_idempotent;
#[cfg(test)]
mod two_replica_merge_converges;
// Named so the VALIDATION.md filter `store::provenance_present` matches the test
// path exactly (the journal write path stamps the provenance columns).
#[cfg(test)]
mod provenance_present;

use std::sync::Mutex;

use rusqlite::Connection;

/// Errors surfaced by the store layer.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

/// The embedded schema migrations. Applied in order at open.
const MIGRATION_0001: &str = include_str!("migrations/0001_init.sql");
/// Tickler concern: `defer_until` column + v_someday/v_calendar views (Plan 03).
const MIGRATION_0002: &str = include_str!("migrations/0002_tickler.sql");
/// Journal + dossier/retention substrate: v_journal redefined + v_values
/// (stated-values vs observed-behavior separation, D-12) (Plan 04).
const MIGRATION_0003: &str = include_str!("migrations/0003_journal_substrate.sql");

/// The store: an op-log-backed SQLite database with the items materialized view.
///
/// The connection is wrapped in a `Mutex` so the store is `Send + Sync` and can
/// be held in Tauri's managed state.
pub struct Store {
    pub(crate) conn: Mutex<Connection>,
}

impl Store {
    /// Open a store at `path`, loading sqlite-vec and applying the migration.
    pub fn open(path: &str) -> Result<Self, StoreError> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    /// Open an in-memory store (used by tests).
    pub fn open_in_memory() -> Result<Self, StoreError> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        vec::register(&conn)?;
        conn.execute_batch(MIGRATION_0001)?;
        conn.execute_batch(MIGRATION_0002)?;
        conn.execute_batch(MIGRATION_0003)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }
}
