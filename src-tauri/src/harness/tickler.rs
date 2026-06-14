//! The deterministic daily tickler (TICK-01..04, D-07/D-08/D-09).
//!
//! The tickler is the offline-always resurfacing mechanism that makes deferral
//! safe: nothing rots silently. It models TWO DISTINCT concerns over the one
//! `items` store (D-08):
//!
//!   * Soft tickler defer (reversible): a deferrable item (`kind` in the
//!     [`SOFT_TICKLER_KINDS`] set) with `status='deferred'` and a `defer_until`.
//!     Once `defer_until ≤ today` the daily [`sweep`] silently resurfaces it
//!     back into the inbox flagged `resurfaced` (D-07) — no notification.
//!   * Hard calendar commitment: a DISTINCT `kind='calendar'` item. The sweep
//!     NEVER touches it; it lives in `v_calendar`, visibly separate from the
//!     soft tickler (TICK-03).
//!
//! The sweep is deterministic against an injectable [`Clock`](crate::store::clock::Clock):
//! the same items + the same clock always produce the same resurfaced set, and a
//! re-run is a no-op on already-resurfaced items (idempotent via `(actor, counter)`).
//! There is NO model and NO network anywhere in this path.

use crate::store::clock::Clock;
use crate::store::ids::{new_op_id, ActorId};
use crate::store::oplog::Op;
use crate::store::Store;

/// The deferrable kinds the tickler can resurface — the soft tickler concern,
/// including the Someday/Maybe set (TICK-04). A hard `calendar` commitment is
/// deliberately NOT in this set, so the sweep never touches it (D-08).
pub const SOFT_TICKLER_KINDS: &[&str] = &["task", "fragment"];

impl Store {
    /// The resurface-eligible deferred set as of `today` (ISO-8601 date): items
    /// whose `defer_until ≤ today`, `status='deferred'`, and `kind` in the soft
    /// tickler set. Hard calendar commitments are excluded by construction.
    ///
    /// Returns `(id, kind)` pairs. This is the exact set [`sweep`] resurfaces and
    /// the set `tickler::someday_tickled_back` asserts a Someday item appears in.
    pub fn deferred_due(&self, today: &str) -> Result<Vec<(String, String)>, crate::store::StoreError> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        // Parameterized only (V5); the kind allow-list is a fixed, code-owned set.
        let placeholders = SOFT_TICKLER_KINDS
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(",");
        let sql = format!(
            "SELECT id, kind FROM items \
             WHERE status = 'deferred' \
               AND defer_until IS NOT NULL \
               AND defer_until <= ?1 \
               AND kind IN ({placeholders}) \
             ORDER BY id"
        );
        let mut stmt = conn.prepare(&sql)?;
        let mut binds: Vec<&dyn rusqlite::ToSql> = vec![&today];
        for k in SOFT_TICKLER_KINDS {
            binds.push(k);
        }
        let rows = stmt.query_map(binds.as_slice(), |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }
}

/// Run the deterministic daily tickler sweep (TICK-02, D-07/D-09).
///
/// Selects the resurface-eligible deferred set as of `clock.today()`
/// ([`Store::deferred_due`]) and, for each item, emits ONE `resurface` op
/// through the op log ([`Store::apply`]) flipping its status back to `active`
/// and marking its payload `resurfaced=true` — SILENTLY (no notification, D-07).
///
/// Deterministic + idempotent: the same items + the same `clock` always produce
/// the same resurfaced set, and a re-run is a no-op on already-resurfaced items
/// (they are no longer `status='deferred'`, so they fall out of the eligible
/// set; even if re-selected, the `(actor, counter)` stamp makes the op a no-op).
/// The sweep NEVER touches hard calendar commitments and contains NO model or
/// network call. Returns the ids it resurfaced.
pub fn sweep(
    store: &Store,
    actor: &ActorId,
    clock: &dyn Clock,
) -> Result<Vec<String>, crate::store::StoreError> {
    let today = clock.now().format("%Y-%m-%d").to_string();
    let due = store.deferred_due(&today)?;

    let mut resurfaced = Vec::with_capacity(due.len());
    for (id, _kind) in due {
        let op = Op::resurface(
            new_op_id(),
            actor.clone(),
            store.next_counter(actor)?,
            clock.now(),
            id.clone(),
        );
        store.apply(&op)?;
        resurfaced.push(id);
    }
    Ok(resurfaced)
}

#[cfg(test)]
mod tickler {
    use crate::store::clock::Clock;
    use crate::store::ids::{new_actor_id, new_item_id, new_op_id};
    use crate::store::item::{Kind, Status};
    use crate::store::oplog::{fixed_ts, Op};
    use crate::store::Store;
    use serde_json::json;

    /// Helper: create an item of `kind` with `text`, then mark it deferred with a
    /// `defer_until`. Returns the new item id.
    fn defer_item(store: &Store, actor: &str, kind: Kind, text: &str, defer_until: &str) -> String {
        let id = new_item_id();
        let create = Op::create_item(
            new_op_id(),
            actor.to_string(),
            store.next_counter(actor).unwrap(),
            fixed_ts(1000),
            id.clone(),
            kind,
            "quicktext",
            json!({ "text": text }),
        );
        store.apply(&create).unwrap();
        let status = Op::set_status(
            new_op_id(),
            actor.to_string(),
            store.next_counter(actor).unwrap(),
            fixed_ts(1001),
            id.clone(),
            Status::Deferred,
        );
        store.apply(&status).unwrap();
        let defer = Op::set_field(
            new_op_id(),
            actor.to_string(),
            store.next_counter(actor).unwrap(),
            fixed_ts(1002),
            id.clone(),
            "defer_until",
            json!(defer_until),
        );
        store.apply(&defer).unwrap();
        id
    }

    /// A soft tickler-deferred item lands ONLY in the someday/tickler view; a hard
    /// calendar commitment lands ONLY in the calendar view. They are distinct
    /// concerns over the single `items` table — neither leaks into the other's
    /// view (D-08, TICK-03).
    #[test]
    fn soft_vs_hard_distinct() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();

        // A soft tickler defer (deferrable kind + defer_until + status=deferred).
        let soft_id = defer_item(&store, &actor, Kind::Task, "water the plants", "2026-06-20");

        // A hard calendar commitment — a DISTINCT kind with time payload.
        let cal_id = new_item_id();
        let cal = Op::create_item(
            new_op_id(),
            actor.clone(),
            store.next_counter(&actor).unwrap(),
            fixed_ts(2000),
            cal_id.clone(),
            Kind::Calendar,
            "quicktext",
            json!({ "text": "dentist", "start": "2026-06-18T09:00:00Z" }),
        );
        store.apply(&cal).unwrap();

        let someday = store.list_someday().unwrap();
        let calendar = store.list_calendar().unwrap();

        // Soft defer is in someday, NOT in calendar.
        assert_eq!(someday.len(), 1, "exactly the soft defer is in v_someday");
        assert_eq!(someday[0].id, soft_id);
        assert_eq!(someday[0].defer_until.as_deref(), Some("2026-06-20"));
        assert!(
            !calendar.iter().any(|r| r.id == soft_id),
            "a soft tickler defer must NOT leak into the calendar view"
        );

        // Hard commitment is in calendar, NOT in someday.
        assert_eq!(calendar.len(), 1, "exactly the calendar commitment is in v_calendar");
        assert_eq!(calendar[0].id, cal_id);
        assert_eq!(calendar[0].start.as_deref(), Some("2026-06-18T09:00:00Z"));
        assert!(
            !someday.iter().any(|r| r.id == cal_id),
            "a hard calendar commitment must NOT leak into the tickler/someday view"
        );

        // There is NO separate calendar base table — v_calendar is a VIEW.
        let conn = store.conn.lock().unwrap();
        let typ: String = conn
            .query_row(
                "SELECT type FROM sqlite_master WHERE name = 'v_calendar'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(typ, "view", "v_calendar must be a CREATE VIEW, not a table");
    }

    /// A Someday/Maybe item (deferrable kind) carrying a due `defer_until` is in
    /// the resurface-eligible deferred set the sweep can tickle back (TICK-04),
    /// so nothing rots silently. A hard calendar commitment is never eligible.
    #[test]
    fn someday_tickled_back() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        let clock = crate::store::clock::FixedClock::new(fixed_ts(1_000_000_000));
        let today = clock.now().format("%Y-%m-%d").to_string();

        // A Someday/Maybe fragment due today (resurface-eligible).
        let due_id = defer_item(&store, &actor, Kind::Fragment, "revisit the idea", "2001-09-09");

        // A future defer (NOT yet due) — must be excluded.
        let _future = defer_item(&store, &actor, Kind::Task, "later thing", "2099-01-01");

        // A hard calendar commitment due today — must NEVER be eligible.
        let cal_id = new_item_id();
        let cal = Op::create_item(
            new_op_id(),
            actor.clone(),
            store.next_counter(&actor).unwrap(),
            fixed_ts(2000),
            cal_id.clone(),
            Kind::Calendar,
            "quicktext",
            json!({ "text": "standup", "start": "2001-09-09T09:00:00Z" }),
        );
        store.apply(&cal).unwrap();

        let due = store.deferred_due(&today).unwrap();
        let ids: Vec<&str> = due.iter().map(|(id, _)| id.as_str()).collect();

        assert!(
            ids.contains(&due_id.as_str()),
            "a Someday item with a due defer_until must be tickle-back eligible"
        );
        assert!(
            !ids.iter().any(|id| *id == cal_id),
            "a hard calendar commitment must never be in the tickler-eligible set"
        );
        assert_eq!(due.len(), 1, "only the due soft-deferred item is eligible");
    }

    /// With a FixedClock, items whose `defer_until ≤ today` and `status='deferred'`
    /// are resurfaced: status flips to `active`, payload is marked `resurfaced=true`,
    /// and they appear in `v_inbox`. Future defers are untouched; hard calendar
    /// commitments are never touched (TICK-02, D-07).
    #[test]
    fn sweep_resurfaces_due() {
        use crate::harness::tickler::sweep;

        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        let clock = crate::store::clock::FixedClock::new(fixed_ts(1_000_000_000));

        let due_id = defer_item(&store, &actor, Kind::Task, "due task", "2001-09-09");
        let future_id = defer_item(&store, &actor, Kind::Task, "future task", "2099-01-01");

        // A hard calendar commitment, also "deferred"-looking by date — never swept.
        let cal_id = new_item_id();
        let cal = Op::create_item(
            new_op_id(),
            actor.clone(),
            store.next_counter(&actor).unwrap(),
            fixed_ts(2000),
            cal_id.clone(),
            Kind::Calendar,
            "quicktext",
            json!({ "text": "standup", "start": "2001-09-09T09:00:00Z" }),
        );
        store.apply(&cal).unwrap();

        let resurfaced = sweep(&store, &actor, &clock).unwrap();
        assert_eq!(resurfaced, vec![due_id.clone()], "only the due item is resurfaced");

        let conn = store.conn.lock().unwrap();
        // Due item: status active + payload.resurfaced true.
        let (status, payload): (String, String) = conn
            .query_row(
                "SELECT status, payload FROM items WHERE id = ?1",
                rusqlite::params![due_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(status, "active", "resurfaced item flips to active");
        let v: serde_json::Value = serde_json::from_str(&payload).unwrap();
        assert_eq!(v["resurfaced"], serde_json::json!(true), "payload flagged resurfaced");

        // Future item: untouched (still deferred, not flagged).
        let fut_status: String = conn
            .query_row(
                "SELECT status FROM items WHERE id = ?1",
                rusqlite::params![future_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(fut_status, "deferred", "future defer is untouched");

        // Calendar commitment: untouched.
        let cal_status: String = conn
            .query_row(
                "SELECT status FROM items WHERE id = ?1",
                rusqlite::params![cal_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(cal_status, "active", "calendar commitment is never swept");
        drop(conn);

        // The resurfaced item now appears in the inbox (D-07).
        let inbox = store.list_inbox().unwrap();
        assert!(
            inbox.iter().any(|r| r.id == due_id),
            "a resurfaced item must reappear silently in v_inbox"
        );
        assert!(
            !inbox.iter().any(|r| r.id == cal_id),
            "a calendar commitment must never be in the inbox"
        );
    }

    /// Running the sweep twice with the same items + same FixedClock produces the
    /// same resurfaced set the first time and a no-op the second time (idempotent
    /// + deterministic) — the materialized state is byte-identical after each of
    /// two redundant runs (TICK-02).
    #[test]
    fn sweep_deterministic() {
        use crate::harness::tickler::sweep;

        fn snapshot(store: &Store) -> String {
            let conn = store.conn.lock().unwrap();
            let mut stmt = conn
                .prepare("SELECT id, status, payload FROM items ORDER BY id")
                .unwrap();
            let rows = stmt
                .query_map([], |r| {
                    Ok(format!(
                        "{}|{}|{}",
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })
                .unwrap();
            rows.map(|r| r.unwrap()).collect::<Vec<_>>().join("\n")
        }

        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        let clock = crate::store::clock::FixedClock::new(fixed_ts(1_000_000_000));

        let a = defer_item(&store, &actor, Kind::Task, "alpha", "2001-09-09");
        let b = defer_item(&store, &actor, Kind::Fragment, "beta", "2000-01-01");

        // First sweep resurfaces both, deterministically (ORDER BY id).
        let mut first = sweep(&store, &actor, &clock).unwrap();
        first.sort();
        let mut expected = vec![a.clone(), b.clone()];
        expected.sort();
        assert_eq!(first, expected, "the resurfaced set is the full due set");

        let after_first = snapshot(&store);

        // Second sweep: the items are now active (not deferred) so the eligible
        // set is empty — a true no-op. State is unchanged.
        let second = sweep(&store, &actor, &clock).unwrap();
        assert!(second.is_empty(), "re-running the sweep resurfaces nothing new");
        let after_second = snapshot(&store);
        assert_eq!(
            after_first, after_second,
            "a redundant sweep must leave items byte-identical (deterministic + idempotent)"
        );
    }
}
