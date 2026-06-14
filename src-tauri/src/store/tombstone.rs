//! Tombstone discipline (DATA-03): deletion is a `status='deleted'` op, never a
//! row removal. The deleted row stays in `items` and disappears from `v_inbox`.

use crate::store::ids::{new_actor_id, new_item_id, new_op_id};
use crate::store::item::{Kind, Status};
use crate::store::oplog::{fixed_ts, Op};
use crate::store::Store;
use serde_json::json;

#[test]
fn delete_is_a_status_tombstone_row_survives_absent_from_inbox() {
    let store = Store::open_in_memory().unwrap();
    let actor = new_actor_id();
    let id = new_item_id();

    // Create a capture → it is in the inbox.
    let create = Op::create_item(
        new_op_id(),
        actor.clone(),
        store.next_counter(&actor).unwrap(),
        fixed_ts(1000),
        id.clone(),
        Kind::Capture,
        "quicktext",
        json!({ "text": "ephemeral thought" }),
    );
    store.apply(&create).unwrap();
    assert_eq!(store.list_inbox().unwrap().len(), 1);

    // Soft-delete via a set_status("deleted") op.
    let delete = Op::set_status(
        new_op_id(),
        actor.clone(),
        store.next_counter(&actor).unwrap(),
        fixed_ts(2000),
        id.clone(),
        Status::Deleted,
    );
    store.apply(&delete).unwrap();

    // The row STILL EXISTS in items (no DELETE FROM), with status 'deleted'.
    let conn = store.conn.lock().unwrap();
    let (count, status): (i64, String) = conn
        .query_row(
            "SELECT COUNT(*), MAX(status) FROM items WHERE id = ?1",
            rusqlite::params![id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(count, 1, "the item row must survive deletion (tombstone)");
    assert_eq!(status, "deleted");
    drop(conn);

    // ...but it is gone from the inbox view.
    assert!(
        store.list_inbox().unwrap().is_empty(),
        "a deleted item must disappear from v_inbox"
    );
}
