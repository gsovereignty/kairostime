//! Two-replica merge convergence (DATA-04, Pitfall 2 — the phase-defining
//! property). Given two op streams from distinct actors, folding stream A then
//! B yields the same final `items` state as folding B then A. The single-actor
//! LWW reducer must be commutative under the documented total order so the same
//! ops later feed a real CRDT engine with no schema rewrite.

use crate::store::ids::new_item_id;
use crate::store::item::{Kind, Status};
use crate::store::oplog::{fixed_ts, Op};
use crate::store::Store;
use serde_json::json;

/// Snapshot the CONVERGED state of one shared item: only the fields the LWW
/// registers settle (status, payload, created_at, kind, source). The row-level
/// `updated_*` bookkeeping reflects the last APPLIED op and is intentionally
/// arrival-order dependent, so it is excluded from the convergence comparison.
fn item_state(store: &Store, id: &str) -> (String, String, String, String, String) {
    let conn = store.conn.lock().unwrap();
    conn.query_row(
        "SELECT status, payload, created_at, kind, source FROM items WHERE id = ?1",
        rusqlite::params![id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    )
    .unwrap()
}

/// Build two op streams from two distinct actors that both touch the SAME item,
/// plus one item each actor owns exclusively.
fn build_streams(shared: &str, a_only: &str, b_only: &str) -> (Vec<Op>, Vec<Op>) {
    let actor_a = "actor-aaaa".to_string();
    let actor_b = "actor-bbbb".to_string();

    let stream_a = vec![
        // A creates the shared item early.
        Op::create_item(
            new_item_id(),
            actor_a.clone(),
            0,
            fixed_ts(100),
            shared.to_string(),
            Kind::Capture,
            "quicktext",
            json!({ "text": "shared by A" }),
        ),
        // A sets the shared item's status at counter 1 / ts 300.
        Op::set_status(
            new_item_id(),
            actor_a.clone(),
            1,
            fixed_ts(300),
            shared.to_string(),
            Status::Done,
        ),
        // A's exclusive item.
        Op::create_item(
            new_item_id(),
            actor_a.clone(),
            2,
            fixed_ts(400),
            a_only.to_string(),
            Kind::Capture,
            "quicktext",
            json!({ "text": "only A" }),
        ),
    ];

    let stream_b = vec![
        // B also creates the shared item (idempotent create on the same id).
        Op::create_item(
            new_item_id(),
            actor_b.clone(),
            0,
            fixed_ts(200),
            shared.to_string(),
            Kind::Capture,
            "quicktext",
            json!({ "text": "shared by B" }),
        ),
        // B sets the shared status at counter 1 / ts 500 — should win (later).
        Op::set_status(
            new_item_id(),
            actor_b.clone(),
            1,
            fixed_ts(500),
            shared.to_string(),
            Status::Deleted,
        ),
        // B's exclusive item.
        Op::create_item(
            new_item_id(),
            actor_b.clone(),
            2,
            fixed_ts(600),
            b_only.to_string(),
            Kind::Capture,
            "quicktext",
            json!({ "text": "only B" }),
        ),
    ];

    (stream_a, stream_b)
}

#[test]
fn folding_either_order_converges() {
    let shared = new_item_id();
    let a_only = new_item_id();
    let b_only = new_item_id();

    // Replica 1: fold A then B.
    let store_ab = Store::open_in_memory().unwrap();
    let (a1, b1) = build_streams(&shared, &a_only, &b_only);
    for op in a1.iter().chain(b1.iter()) {
        store_ab.apply(op).unwrap();
    }

    // Replica 2: fold B then A.
    let store_ba = Store::open_in_memory().unwrap();
    let (a2, b2) = build_streams(&shared, &a_only, &b_only);
    for op in b2.iter().chain(a2.iter()) {
        store_ba.apply(op).unwrap();
    }

    // The shared item must converge identically regardless of fold order.
    assert_eq!(
        item_state(&store_ab, &shared),
        item_state(&store_ba, &shared),
        "shared item must converge under either fold order (LWW commutativity)"
    );

    // Both replicas must also agree on the exclusive items.
    assert_eq!(item_state(&store_ab, &a_only), item_state(&store_ba, &a_only));
    assert_eq!(item_state(&store_ab, &b_only), item_state(&store_ba, &b_only));

    // And the documented winner (highest (counter, ts, actor)) holds: B's
    // status op (counter 1, ts 500) dominates A's (counter 1, ts 300), and B's
    // create payload (ts 200) dominates A's (ts 100).
    let (status, payload, ..) = item_state(&store_ab, &shared);
    assert_eq!(status, "deleted", "the higher (counter, ts, actor) status wins");
    assert_eq!(
        payload, "{\"text\":\"shared by B\"}",
        "the higher-ts create payload wins per-field LWW"
    );
}
