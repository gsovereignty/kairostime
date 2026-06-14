//! Op-log idempotency (DATA-04): applying an op with an already-present
//! `(actor, counter)` is a no-op — the `items` materialized state is identical
//! before and after the second apply.

use crate::store::ids::{new_actor_id, new_item_id, new_op_id};
use crate::store::item::Kind;
use crate::store::oplog::{fixed_ts, Op};
use crate::store::Store;
use serde_json::json;

/// Snapshot the full items table as a stable, comparable string.
fn snapshot(store: &Store) -> String {
    let conn = store.conn.lock().unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT id, kind, status, created_at, source, payload, \
             updated_actor, updated_counter FROM items ORDER BY id",
        )
        .unwrap();
    let rows = stmt
        .query_map([], |r| {
            Ok(format!(
                "{}|{}|{}|{}|{}|{}|{}|{}",
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, i64>(7)?,
            ))
        })
        .unwrap();
    rows.map(|r| r.unwrap()).collect::<Vec<_>>().join("\n")
}

#[test]
fn applying_same_actor_counter_twice_is_a_noop() {
    let store = Store::open_in_memory().unwrap();
    let actor = new_actor_id();
    let id = new_item_id();

    // A fully-stamped op (same op twice — identical actor+counter).
    let op = Op::create_item(
        new_op_id(),
        actor.clone(),
        0,
        fixed_ts(1000),
        id.clone(),
        Kind::Capture,
        "quicktext",
        json!({ "text": "do the thing" }),
    );

    store.apply(&op).unwrap();
    let after_first = snapshot(&store);

    // Apply the SAME (actor, counter) again.
    store.apply(&op).unwrap();
    let after_second = snapshot(&store);

    assert_eq!(
        after_first, after_second,
        "re-applying the same (actor, counter) must leave items byte-identical"
    );

    // And the op_log itself has exactly one entry for that (actor, counter).
    let conn = store.conn.lock().unwrap();
    let n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM op_log WHERE actor = ?1 AND counter = 0",
            rusqlite::params![actor],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 1, "the op log must not duplicate an (actor, counter)");
}
