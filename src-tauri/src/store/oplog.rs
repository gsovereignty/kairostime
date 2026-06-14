//! Append-only op log + single-actor LWW materialized-view reducer
//! (DATA-03, DATA-04 — the phase-defining pattern).
//!
//! No code ever does an in-place `UPDATE`/`DELETE` on `items` directly. Every
//! mutation is appended to `op_log` as a small idempotent op stamped
//! `(actor, counter)`; [`apply`] folds the op into the `items` materialized
//! table. Today the fold is last-writer-wins for a single actor; the same ops
//! later feed a real CRDT engine (Loro) with NO schema rewrite. Soft delete is
//! `Change::SetStatus("deleted")` ONLY — never `DELETE FROM items`.

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ids::{ActorId, ItemId, OpId};
use super::item::{Kind, Status};
use super::{Store, StoreError};

/// A single mutation. Each variant is idempotent under `(actor, counter)`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Change {
    /// Create a new item (e.g. a capture).
    CreateItem {
        kind: String,
        source: String,
        payload: Value,
    },
    /// Set a single scalar column on an existing item.
    SetField { field: String, value: Value },
    /// Flip an item's status (soft delete = `"deleted"`).
    SetStatus { status: String },
    /// Resurface a deferred item back into the inbox (tickler, D-07).
    Resurface,
}

/// A stamped, idempotent op.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Op {
    pub op_id: OpId,
    pub actor: ActorId,
    pub counter: i64,
    pub ts: DateTime<Utc>,
    pub target: ItemId,
    pub change: Change,
}

impl Op {
    /// Build a `create_item` op for `kind` with a JSON `payload`.
    ///
    /// The wide signature is intentional: every op carries the full stamped
    /// envelope `(op_id, actor, counter, ts, target)` plus its change fields, so
    /// the same call site later feeds a real CRDT engine unchanged.
    #[allow(clippy::too_many_arguments)]
    pub fn create_item(
        op_id: OpId,
        actor: ActorId,
        counter: i64,
        ts: DateTime<Utc>,
        target: ItemId,
        kind: Kind,
        source: &str,
        payload: Value,
    ) -> Self {
        Op {
            op_id,
            actor,
            counter,
            ts,
            target,
            change: Change::CreateItem {
                kind: kind.as_str().to_string(),
                source: source.to_string(),
                payload,
            },
        }
    }

    /// Build a `set_status` op (soft delete / lifecycle transition).
    pub fn set_status(
        op_id: OpId,
        actor: ActorId,
        counter: i64,
        ts: DateTime<Utc>,
        target: ItemId,
        status: Status,
    ) -> Self {
        Op {
            op_id,
            actor,
            counter,
            ts,
            target,
            change: Change::SetStatus {
                status: status.as_str().to_string(),
            },
        }
    }

    /// Build a `set_field` op for a known-safe scalar column (e.g. `defer_until`).
    pub fn set_field(
        op_id: OpId,
        actor: ActorId,
        counter: i64,
        ts: DateTime<Utc>,
        target: ItemId,
        field: &str,
        value: Value,
    ) -> Self {
        Op {
            op_id,
            actor,
            counter,
            ts,
            target,
            change: Change::SetField {
                field: field.to_string(),
                value,
            },
        }
    }

    /// Build a `resurface` op (silent tickler resurface, D-07): flips status back
    /// to `active` and marks the payload `resurfaced=true`.
    pub fn resurface(
        op_id: OpId,
        actor: ActorId,
        counter: i64,
        ts: DateTime<Utc>,
        target: ItemId,
    ) -> Self {
        Op {
            op_id,
            actor,
            counter,
            ts,
            target,
            change: Change::Resurface,
        }
    }
}

/// Total order used by the single-actor LWW fold. A field write wins when its
/// `(counter, actor)` is highest; `ts` is the documented tiebreak before
/// `actor`. Structured so a real CRDT fold can replace this without touching
/// the schema.
fn dominates(
    new_counter: i64,
    new_ts: &str,
    new_actor: &str,
    cur_counter: i64,
    cur_ts: &str,
    cur_actor: &str,
) -> bool {
    (new_counter, new_ts, new_actor) > (cur_counter, cur_ts, cur_actor)
}

impl Store {
    /// The next monotonic counter for `actor` (max applied + 1).
    pub fn next_counter(&self, actor: &str) -> Result<i64, StoreError> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let max: Option<i64> = conn
            .query_row(
                "SELECT MAX(counter) FROM op_log WHERE actor = ?1",
                params![actor],
                |r| r.get(0),
            )
            .optional()?
            .flatten();
        Ok(max.map(|m| m + 1).unwrap_or(0))
    }

    /// Append `op` to the log and fold it into `items`.
    ///
    /// Idempotent: if `(actor, counter)` is already present the whole call is a
    /// no-op and the materialized state is unchanged.
    pub fn apply(&self, op: &Op) -> Result<(), StoreError> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        Self::apply_on(&conn, op)
    }

    fn apply_on(conn: &Connection, op: &Op) -> Result<(), StoreError> {
        let ts = op.ts.to_rfc3339();
        let change_json = serde_json::to_string(&op.change)?;

        // Append to the log; ON CONFLICT(actor,counter) DO NOTHING gives
        // idempotency. If the row already existed, skip the fold entirely.
        let inserted = conn.execute(
            "INSERT INTO op_log (op_id, actor, counter, ts, target, change)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(actor, counter) DO NOTHING",
            params![op.op_id, op.actor, op.counter, ts, op.target, change_json],
        )?;
        if inserted == 0 {
            return Ok(()); // duplicate (actor, counter) → no-op
        }

        Self::fold(conn, op, &ts)
    }

    /// Fold a single op into the `items` materialized row.
    ///
    /// Each mutated column is a per-field last-writer-wins register backed by
    /// `field_stamps`: a write lands only when the op's `(counter, ts, actor)`
    /// strictly dominates that field's stored stamp. Per-field LWW makes the
    /// fold commutative — folding two op streams in either order converges to
    /// identical `items` state. `created_at` is the one EARLIEST-wins field so
    /// the creation time is deterministic regardless of arrival order.
    fn fold(conn: &Connection, op: &Op, ts: &str) -> Result<(), StoreError> {
        match &op.change {
            Change::CreateItem {
                kind,
                source,
                payload,
            } => {
                let payload_str = serde_json::to_string(payload)?;
                // Seed the row on first sight of the id. All real field values
                // are then settled by the LWW registers below, so the raw seed
                // values never decide the converged state.
                conn.execute(
                    "INSERT INTO items
                       (id, kind, status, created_at, source, payload,
                        updated_actor, updated_counter, updated_ts)
                     VALUES (?1, ?2, 'active', ?3, ?4, ?5, ?6, ?7, ?3)
                     ON CONFLICT(id) DO NOTHING",
                    params![
                        op.target, kind, ts, source, payload_str, op.actor, op.counter
                    ],
                )?;
                Self::set_field_lww(conn, op, ts, "kind", kind)?;
                Self::set_field_lww(conn, op, ts, "source", source)?;
                Self::set_field_lww(conn, op, ts, "payload", &payload_str)?;
                // created_at: earliest creating op wins (deterministic).
                Self::set_created_at_earliest(conn, op, ts)?;
            }
            Change::SetStatus { status } => {
                Self::set_field_lww(conn, op, ts, "status", status)?;
            }
            Change::Resurface => {
                // Silent tickler resurface (D-07): flip status back to active AND
                // mark the payload `resurfaced=true` so the item is visibly flagged
                // on the next inbox visit — no notification, no row mutation. Both
                // are per-field LWW writes through the op log, so a re-run with the
                // same (actor, counter) is a no-op (idempotent + deterministic).
                Self::set_field_lww(conn, op, ts, "status", "active")?;
                let current: Option<String> = conn
                    .query_row(
                        "SELECT payload FROM items WHERE id = ?1",
                        params![op.target],
                        |r| r.get(0),
                    )
                    .optional()?;
                if let Some(payload_str) = current {
                    let mut payload: Value =
                        serde_json::from_str(&payload_str).unwrap_or_else(|_| serde_json::json!({}));
                    if let Some(obj) = payload.as_object_mut() {
                        obj.insert("resurfaced".to_string(), Value::Bool(true));
                    }
                    let marked = serde_json::to_string(&payload)?;
                    Self::set_field_lww(conn, op, ts, "payload", &marked)?;
                }
            }
            Change::SetField { field, value } => {
                // Only an allow-list of scalar columns may be set this way;
                // never interpolate `field` into SQL unchecked (V5).
                let column = match field.as_str() {
                    "source" => "source",
                    "project_id" => "project_id",
                    "payload" => "payload",
                    "observed_at" => "observed_at",
                    "source_signal" => "source_signal",
                    "supersedes" => "supersedes",
                    "defer_until" => "defer_until", // soft tickler concern (TICK-01)
                    _ => return Ok(()),            // unknown field → ignore (forward-compat)
                };
                let as_text = match value {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                Self::set_field_lww(conn, op, ts, column, &as_text)?;
            }
        }
        Ok(())
    }

    /// Read the winning stamp for `(item, field)`, if any.
    fn field_stamp(
        conn: &Connection,
        target: &str,
        field: &str,
    ) -> Result<Option<(i64, String, String)>, StoreError> {
        Ok(conn
            .query_row(
                "SELECT counter, ts, actor FROM field_stamps WHERE item_id = ?1 AND field = ?2",
                params![target, field],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?)
    }

    /// Record `(item, field) -> (counter, ts, actor)` as the new winner.
    fn record_stamp(conn: &Connection, op: &Op, ts: &str, field: &str) -> Result<(), StoreError> {
        conn.execute(
            "INSERT INTO field_stamps (item_id, field, counter, ts, actor)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(item_id, field) DO UPDATE SET
               counter = excluded.counter, ts = excluded.ts, actor = excluded.actor",
            params![op.target, field, op.counter, ts, op.actor],
        )?;
        // Keep the row-level bookkeeping current with the most recent applied op.
        conn.execute(
            "UPDATE items SET updated_actor = ?1, updated_counter = ?2, updated_ts = ?3 WHERE id = ?4",
            params![op.actor, op.counter, ts, op.target],
        )?;
        Ok(())
    }

    /// Per-field LWW write to a known-safe `column`. Applies only if this op's
    /// `(counter, ts, actor)` strictly dominates the field's stored stamp.
    /// Column names come from fixed allow-lists in `fold`, never user input
    /// (injection-safe, V5).
    fn set_field_lww(
        conn: &Connection,
        op: &Op,
        ts: &str,
        column: &str,
        value: &str,
    ) -> Result<(), StoreError> {
        // The item row must exist (seeded by its create).
        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM items WHERE id = ?1",
                params![op.target],
                |_| Ok(true),
            )
            .optional()?
            .unwrap_or(false);
        if !exists {
            return Ok(());
        }

        if let Some((c_counter, c_ts, c_actor)) = Self::field_stamp(conn, &op.target, column)? {
            if !dominates(op.counter, ts, &op.actor, c_counter, &c_ts, &c_actor) {
                return Ok(());
            }
        }

        let sql = format!("UPDATE items SET {column} = ?1 WHERE id = ?2");
        conn.execute(&sql, params![value, op.target])?;
        Self::record_stamp(conn, op, ts, column)?;
        Ok(())
    }

    /// `created_at` uses earliest-wins (the smallest ts), so the creation time
    /// converges deterministically regardless of op-arrival order.
    fn set_created_at_earliest(conn: &Connection, op: &Op, ts: &str) -> Result<(), StoreError> {
        conn.execute(
            "UPDATE items SET created_at = ?1 WHERE id = ?2 AND ?1 < created_at",
            params![ts, op.target],
        )?;
        Ok(())
    }
}

/// Build a deterministic timestamp from a second offset (test helper).
#[cfg(test)]
pub(crate) fn fixed_ts(secs: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(secs, 0).unwrap()
}
