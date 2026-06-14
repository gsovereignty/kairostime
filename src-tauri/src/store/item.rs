//! The unified "item with a type" model (DATA-01).
//!
//! Every record is an `Item`: shared columns + a type-specific JSON `payload`.
//! GTD lists are views over the one `items` table, never separate tables.

use serde::{Deserialize, Serialize};

/// The type of an item. One unified table, branching only in `kind` + payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Task,
    Note,
    Project,
    Reference,
    Goal,
    Fragment,
    Journal,
    Capture,
    /// A hard calendar commitment — a DISTINCT concern from a soft tickler
    /// defer (D-08). Carries fixed time fields in its payload; never touched by
    /// the tickler sweep.
    Calendar,
    /// A STATED VALUE — something the user explicitly says matters (D-12).
    /// Structurally DISTINCT from observed behavior (journal entries / captures,
    /// which record what the user actually said/did), so the later dossier can
    /// compare stated values against actual behavior with no schema rewrite. This
    /// is a foundation only: nothing computes or reconciles the gap this phase.
    Value,
}

impl Kind {
    /// The string stored in the `kind` column.
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Task => "task",
            Kind::Note => "note",
            Kind::Project => "project",
            Kind::Reference => "reference",
            Kind::Goal => "goal",
            Kind::Fragment => "fragment",
            Kind::Journal => "journal",
            Kind::Capture => "capture",
            Kind::Calendar => "calendar",
            Kind::Value => "value",
        }
    }
}

/// Item lifecycle status. Deletion is a tombstone (`Deleted`), never a row
/// removal (DATA-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Active,
    Deferred,
    Done,
    Deleted,
}

impl Status {
    /// The string stored in the `status` column.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Active => "active",
            Status::Deferred => "deferred",
            Status::Done => "done",
            Status::Deleted => "deleted",
        }
    }
}

/// A materialized item row (the folded current state).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub kind: String,
    pub status: String,
    pub created_at: String,
    pub source: String,
    pub project_id: Option<String>,
    pub payload: String,
    pub observed_at: Option<String>,
    pub source_signal: Option<String>,
    pub supersedes: Option<String>,
    pub updated_actor: String,
    pub updated_counter: i64,
}
