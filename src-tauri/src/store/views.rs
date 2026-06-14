//! Typed read queries over the GTD views (DATA-05).
//!
//! GTD lists are SQL VIEWS over the single `items` materialized table
//! (`v_inbox`, `v_someday`, `v_journal`), never separate base tables. The
//! WebView reads these only through Tauri commands — it never sees SQL.

use rusqlite::Connection;
use serde::Serialize;

use super::{Store, StoreError};

/// A row as surfaced to the UI for the inbox list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InboxRow {
    pub id: String,
    /// The capture text, extracted from the item payload.
    pub text: String,
    pub created_at: String,
}

impl Store {
    /// Read the inbox view (`v_inbox`): active captures, time-ordered.
    pub fn list_inbox(&self) -> Result<Vec<InboxRow>, StoreError> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        Self::list_inbox_on(&conn)
    }

    fn list_inbox_on(conn: &Connection) -> Result<Vec<InboxRow>, StoreError> {
        let mut stmt =
            conn.prepare("SELECT id, payload, created_at FROM v_inbox ORDER BY created_at")?;
        let rows = stmt.query_map([], |r| {
            let id: String = r.get(0)?;
            let payload: String = r.get(1)?;
            let created_at: String = r.get(2)?;
            Ok((id, payload, created_at))
        })?;

        let mut out = Vec::new();
        for row in rows {
            let (id, payload, created_at) = row?;
            let text = serde_json::from_str::<serde_json::Value>(&payload)
                .ok()
                .and_then(|v| v.get("text").and_then(|t| t.as_str().map(String::from)))
                .unwrap_or_default();
            out.push(InboxRow {
                id,
                text,
                created_at,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use crate::store::ids::{new_actor_id, new_item_id, new_op_id};
    use crate::store::item::Kind;
    use crate::store::oplog::{fixed_ts, Op};
    use crate::store::Store;
    use serde_json::json;

    /// A create_item{capture} op surfaces the item in `v_inbox`; `v_inbox` is a
    /// VIEW, not a base table, and no separate inbox table exists.
    #[test]
    fn store_views_inbox_is_a_view_over_items() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        let id = new_item_id();
        let op = Op::create_item(
            new_op_id(),
            actor.clone(),
            store.next_counter(&actor).unwrap(),
            fixed_ts(1000),
            id.clone(),
            Kind::Capture,
            "quicktext",
            json!({ "text": "buy milk" }),
        );
        store.apply(&op).unwrap();

        let inbox = store.list_inbox().unwrap();
        assert_eq!(inbox.len(), 1);
        assert_eq!(inbox[0].id, id);
        assert_eq!(inbox[0].text, "buy milk");

        // v_inbox must be a VIEW, and there must be no separate inbox table.
        let conn = store.conn.lock().unwrap();
        let typ: String = conn
            .query_row(
                "SELECT type FROM sqlite_master WHERE name = 'v_inbox'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(typ, "view", "v_inbox must be a CREATE VIEW, not a table");

        let inbox_table: Option<String> = conn
            .query_row(
                "SELECT name FROM sqlite_master WHERE type='table' AND name='inbox'",
                [],
                |r| r.get(0),
            )
            .ok();
        assert!(inbox_table.is_none(), "no separate inbox base table may exist");
    }
}
