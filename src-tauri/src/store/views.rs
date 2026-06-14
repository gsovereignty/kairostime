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

/// A soft tickler-deferred Someday/Maybe row (`v_someday`): a deferrable item
/// carrying `defer_until`, distinct from the hard calendar (TICK-03/TICK-04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SomedayRow {
    pub id: String,
    pub kind: String,
    /// The item text, extracted from the payload.
    pub text: String,
    /// ISO-8601 due date; `None` if deferred with no explicit due date.
    pub defer_until: Option<String>,
    pub created_at: String,
}

/// A re-readable journal entry row (`v_journal`): a `kind='journal'` item whose
/// verbatim text lives in `payload.text`, carrying provenance (`source_signal` +
/// `observed_at`) so it can later be corrected (REFL-02, DATA-06). Newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JournalRow {
    pub id: String,
    /// The verbatim entry text, extracted from the payload.
    pub text: String,
    /// The provenance signal (e.g. `"journal"`) — never null for a real entry.
    pub source_signal: Option<String>,
    /// When the entry was observed/written (ISO-8601) — provenance (DATA-06).
    pub observed_at: Option<String>,
    pub created_at: String,
}

/// A hard calendar-commitment row (`v_calendar`): a `kind='calendar'` item with
/// fixed time fields in its payload. A DISTINCT concern from the soft tickler;
/// the sweep never touches these (D-08).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CalendarRow {
    pub id: String,
    /// The commitment title, extracted from the payload.
    pub text: String,
    /// ISO-8601 start time from the payload (`None` if absent).
    pub start: Option<String>,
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
            let text = payload_text(&payload);
            out.push(InboxRow {
                id,
                text,
                created_at,
            });
        }
        Ok(out)
    }

    /// Read the Someday/Maybe view (`v_someday`): soft tickler-deferred items.
    pub fn list_someday(&self) -> Result<Vec<SomedayRow>, StoreError> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, kind, payload, defer_until, created_at FROM v_someday \
             ORDER BY COALESCE(defer_until, created_at)",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, kind, payload, defer_until, created_at) = row?;
            out.push(SomedayRow {
                id,
                kind,
                text: payload_text(&payload),
                defer_until,
                created_at,
            });
        }
        Ok(out)
    }

    /// Read the journal view (`v_journal`): re-readable entries, newest first.
    /// Each row carries its verbatim text plus provenance (`source_signal` +
    /// `observed_at`) so an entry stays a plain, correctable artifact (REFL-02).
    pub fn list_journal(&self) -> Result<Vec<JournalRow>, StoreError> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt = conn.prepare(
            "SELECT id, payload, source_signal, observed_at, created_at \
             FROM v_journal ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, payload, source_signal, observed_at, created_at) = row?;
            out.push(JournalRow {
                id,
                text: payload_text(&payload),
                source_signal,
                observed_at,
                created_at,
            });
        }
        Ok(out)
    }

    /// Read the hard calendar view (`v_calendar`): a DISTINCT concern from the
    /// soft tickler. The sweep never resurfaces these.
    pub fn list_calendar(&self) -> Result<Vec<CalendarRow>, StoreError> {
        let conn = self.conn.lock().expect("store mutex poisoned");
        let mut stmt =
            conn.prepare("SELECT id, payload, created_at FROM v_calendar ORDER BY created_at")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, payload, created_at) = row?;
            let parsed = serde_json::from_str::<serde_json::Value>(&payload).ok();
            let text = parsed
                .as_ref()
                .and_then(|v| v.get("text").and_then(|t| t.as_str().map(String::from)))
                .unwrap_or_default();
            let start = parsed
                .as_ref()
                .and_then(|v| v.get("start").and_then(|t| t.as_str().map(String::from)));
            out.push(CalendarRow {
                id,
                text,
                start,
                created_at,
            });
        }
        Ok(out)
    }
}

/// Extract the `text` field from a JSON payload string (empty if absent).
fn payload_text(payload: &str) -> String {
    serde_json::from_str::<serde_json::Value>(payload)
        .ok()
        .and_then(|v| v.get("text").and_then(|t| t.as_str().map(String::from)))
        .unwrap_or_default()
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
