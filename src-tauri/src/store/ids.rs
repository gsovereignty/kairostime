//! Client-generated stable ids (DATA-02).
//!
//! Item and op ids are UUIDv7 — time-ordered, index-friendly, globally unique,
//! generated on the client before insert. There is no autoincrement anywhere.

use uuid::Uuid;

/// A stable, client-generated id for an item.
pub type ItemId = String;

/// A stable, client-generated id for an op.
pub type OpId = String;

/// A stable per-device/replica actor id.
pub type ActorId = String;

/// Generate a fresh time-ordered UUIDv7 item id.
pub fn new_item_id() -> ItemId {
    Uuid::now_v7().to_string()
}

/// Generate a fresh time-ordered UUIDv7 op id.
pub fn new_op_id() -> OpId {
    Uuid::now_v7().to_string()
}

/// Generate a fresh actor id (one per device/replica, persisted by the caller).
pub fn new_actor_id() -> ActorId {
    Uuid::now_v7().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;
    use std::collections::HashSet;

    /// 1000 generated item ids are unique and sort in monotonic (time-ordered)
    /// order — UUIDv7, never autoincrement (DATA-02).
    #[test]
    fn item_ids_unique_and_monotonic() {
        let mut ids = Vec::with_capacity(1000);
        for _ in 0..1000 {
            ids.push(new_item_id());
        }

        let set: HashSet<&String> = ids.iter().collect();
        assert_eq!(set.len(), 1000, "all 1000 ids must be unique");

        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(
            ids, sorted,
            "UUIDv7 ids must already be in monotonic time-ordered sequence"
        );
    }

    /// `next_counter` is strictly monotonic per actor and starts at 0.
    #[test]
    fn per_actor_counter_is_monotonic() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();

        // With no ops applied, the first counter is 0.
        assert_eq!(store.next_counter(&actor).unwrap(), 0);

        // After applying ops the counter strictly increases (verified via the
        // oplog tests); here we assert the empty-state contract and that a
        // distinct actor also starts at 0 (independent sequences).
        let other = new_actor_id();
        assert_eq!(store.next_counter(&other).unwrap(), 0);
        assert_ne!(actor, other);
    }
}
