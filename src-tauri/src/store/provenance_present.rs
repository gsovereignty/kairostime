//! `store::provenance_present` — the provenance foundation (DATA-06, D-12).
//!
//! Named to match the VALIDATION.md filter `store::provenance_present` exactly.
//! A journal entry (the canonical provenance-bearing item) MUST carry a populated
//! `source_signal` + `observed_at` on its materialized row — the columns reserved
//! in 0001 are populated through the op log, never null. This is the schema-level
//! guarantee that lets an entry/belief be corrected and traced to its source.

use crate::harness::journal::{write_entry, JOURNAL_SOURCE_SIGNAL};
use crate::store::clock::FixedClock;
use crate::store::ids::new_actor_id;
use crate::store::Store;
use chrono::{TimeZone, Utc};

/// A persisted journal item row carries non-null provenance: `source_signal`
/// (`"journal"`) and an `observed_at` timestamp matching the write clock.
#[test]
fn provenance_columns_are_populated_not_null() {
    let store = Store::open_in_memory().unwrap();
    let actor = new_actor_id();
    let observed = Utc.with_ymd_and_hms(2026, 6, 15, 7, 15, 0).unwrap();
    let clock = FixedClock::new(observed);

    let id = write_entry(&store, &actor, &clock, "entry carrying provenance").unwrap();

    let conn = store.conn.lock().unwrap();
    let (signal, observed_at): (Option<String>, Option<String>) = conn
        .query_row(
            "SELECT source_signal, observed_at FROM items WHERE id = ?1",
            rusqlite::params![id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();

    assert_eq!(
        signal.as_deref(),
        Some(JOURNAL_SOURCE_SIGNAL),
        "source_signal must be populated (provenance present, DATA-06)"
    );
    assert!(
        observed_at.is_some(),
        "observed_at must NOT be null — provenance present (DATA-06)"
    );
    assert_eq!(
        observed_at.as_deref(),
        Some(observed.to_rfc3339().as_str()),
        "observed_at must match the write clock instant"
    );
}
