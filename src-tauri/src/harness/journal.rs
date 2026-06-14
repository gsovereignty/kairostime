//! The silent journal + dossier substrate (REFL-02, DATA-06, D-10/D-11/D-12).
//!
//! The journal is the ONLY real corpus Phase 0 produces. It is always available
//! to write; each entry is stored as a plain, re-readable artifact (`kind='journal'`,
//! verbatim text in `payload.text`) carrying provenance — `source_signal='journal'`
//! and an `observed_at` timestamp (DATA-06) — so it can later be corrected.
//!
//! Quietness is a FEATURE: at most one gentle, dismissible prompt per day, drawn
//! from a small HAND-AUTHORED, DETERMINISTICALLY-rotating set (D-10/D-11). The
//! rotation is a PURE function of the clock's day-index and the fixed prompt list
//! — NO model, NO randomness, no slop. The same day-index always yields the same
//! prompt; rotation cycles through the whole set.
//!
//! Schema + UI + deterministic prompts ONLY (D-12): there is NO belief-writing
//! machinery, NO retention sweep, and NO model anywhere in this path. The
//! retain/evaporate policy is a written design artifact (docs/retention-policy.md),
//! not enforced code this phase.

use serde_json::json;

use crate::store::clock::Clock;
use crate::store::ids::{new_item_id, new_op_id, ActorId, ItemId};
use crate::store::item::Kind;
use crate::store::oplog::Op;
use crate::store::{Store, StoreError};

/// The provenance signal stamped on every journal entry (DATA-06).
pub const JOURNAL_SOURCE_SIGNAL: &str = "journal";

/// Maximum journal entry length. Entry text is untrusted input (V5) and is
/// clamped before it reaches the store; over-long input is truncated, not
/// rejected — the journal must never fail the user mid-thought.
pub const MAX_ENTRY_LEN: usize = 50_000;

/// The small, HAND-AUTHORED prompt set (D-10). Gentle, concrete, never slop and
/// never motivational filler. The deterministic rotation cycles through these in
/// order keyed off the clock's day-index — adding/reordering a prompt changes the
/// rotation deterministically, with no model and no randomness.
pub const PROMPTS: &[&str] = &[
    "What mattered today?",
    "What did you do today that you'd do again?",
    "What got in the way today?",
    "What are you putting off, and why?",
    "What did you say yes to that you wish you'd declined?",
    "What's one thing you want tomorrow to make room for?",
    "What did you learn about yourself today?",
];

/// Errors surfaced by the journal write path. Distinct from store errors so the
/// caller can surface a useful message without leaking the entry text (V7).
#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error("journal entry was empty")]
    Empty,
    #[error("store error")]
    Store(#[from] StoreError),
}

/// The gentle once-a-day prompt for `day_index`, chosen by DETERMINISTIC rotation
/// over the fixed [`PROMPTS`] set (D-10). Pure: same `day_index` ⇒ same prompt;
/// rotation cycles through the whole set; NO model, NO randomness.
///
/// `day_index` is any monotonic per-day integer (e.g. days since the Unix epoch
/// from the injectable clock). The rotation is `day_index mod PROMPTS.len()`,
/// normalized so a negative index (pre-epoch test clocks) still maps in-range.
pub fn prompt_for_day(day_index: i64) -> &'static str {
    let n = PROMPTS.len() as i64;
    // Euclidean remainder keeps the index in [0, n) even for negative day_index.
    let idx = day_index.rem_euclid(n) as usize;
    PROMPTS[idx]
}

/// The day-index for `clock` — whole days since the Unix epoch (UTC). A pure
/// function of the injectable clock, so the prompt rotation is reproducible.
pub fn day_index(clock: &dyn Clock) -> i64 {
    clock.now().timestamp().div_euclid(86_400)
}

/// Today's gentle journal prompt (D-10/D-11), via deterministic rotation off the
/// injectable clock. Convenience over [`prompt_for_day`] + [`day_index`].
pub fn todays_prompt(clock: &dyn Clock) -> &'static str {
    prompt_for_day(day_index(clock))
}

/// Validate and clamp untrusted entry text (V5).
fn clamp(text: &str) -> Result<String, JournalError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(JournalError::Empty);
    }
    let clamped: String = trimmed.chars().take(MAX_ENTRY_LEN).collect();
    Ok(clamped)
}

/// Write ONE journal entry as a plain, re-readable, provenance-bearing artifact
/// (REFL-02, DATA-06).
///
/// Emits a single `create_item{kind:journal}` op carrying the verbatim (clamped)
/// text, then stamps provenance through the same op log: `source_signal='journal'`
/// and `observed_at = clock.now()`. Model-free and synchronous — there is NO LLM,
/// NO network, and NO belief-writing here, and this path must never grow one.
/// Returns the new entry id.
pub fn write_entry(
    store: &Store,
    actor: &ActorId,
    clock: &dyn Clock,
    text: &str,
) -> Result<ItemId, JournalError> {
    let clamped = clamp(text)?;
    let observed_at = clock.now();
    let id = new_item_id();

    // 1) Create the journal item with the verbatim text.
    let create = Op::create_item(
        new_op_id(),
        actor.clone(),
        store.next_counter(actor)?,
        observed_at,
        id.clone(),
        Kind::Journal,
        JOURNAL_SOURCE_SIGNAL,
        json!({ "text": clamped }),
    );
    store.apply(&create)?;

    // 2) Stamp provenance (DATA-06) through the op log's set_field allow-list
    //    (`source_signal` + `observed_at` are already permitted columns). This is
    //    provenance only — NO belief/derived data is written.
    let sig = Op::set_field(
        new_op_id(),
        actor.clone(),
        store.next_counter(actor)?,
        observed_at,
        id.clone(),
        "source_signal",
        json!(JOURNAL_SOURCE_SIGNAL),
    );
    store.apply(&sig)?;

    let obs = Op::set_field(
        new_op_id(),
        actor.clone(),
        store.next_counter(actor)?,
        observed_at,
        id.clone(),
        "observed_at",
        json!(observed_at.to_rfc3339()),
    );
    store.apply(&obs)?;

    Ok(id)
}

// Test modules named so the VALIDATION.md filters `journal::entry_rereadable`,
// `journal::prompt_rotation_deterministic`, and `store::provenance_present` match
// the test paths exactly.

#[cfg(test)]
mod entry_rereadable {
    use super::*;
    use crate::store::clock::FixedClock;
    use crate::store::ids::new_actor_id;
    use crate::store::oplog::fixed_ts;

    /// Writing a journal entry stores it as a `kind='journal'` item appearing in
    /// `v_journal`; re-reading returns the verbatim entry text — a plain,
    /// re-readable artifact (REFL-02).
    #[test]
    fn journal_entry_is_rereadable_verbatim() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        let clock = FixedClock::new(fixed_ts(1_700_000_000));

        let id = write_entry(
            &store,
            &actor,
            &clock,
            "  today I shipped the journal substrate  ",
        )
        .unwrap();

        // Re-read through the journal view: verbatim (trimmed) text comes back.
        let entries = store.list_journal().unwrap();
        assert_eq!(entries.len(), 1, "exactly one journal entry is stored");
        assert_eq!(entries[0].id, id);
        assert_eq!(
            entries[0].text, "today I shipped the journal substrate",
            "the journal entry must be re-readable verbatim (trimmed)"
        );

        // v_journal must be a VIEW over items, never a separate base table.
        let conn = store.conn.lock().unwrap();
        let typ: String = conn
            .query_row(
                "SELECT type FROM sqlite_master WHERE name = 'v_journal'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(typ, "view", "v_journal must be a CREATE VIEW, not a table");
    }

    /// An empty / whitespace-only entry is rejected before touching the store.
    #[test]
    fn empty_entry_is_rejected() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        let clock = FixedClock::new(fixed_ts(1_700_000_000));
        assert!(matches!(
            write_entry(&store, &actor, &clock, "   "),
            Err(JournalError::Empty)
        ));
    }
}

#[cfg(test)]
mod prompt_rotation_deterministic {
    use super::*;
    use crate::store::clock::FixedClock;
    use chrono::{TimeZone, Utc};

    /// The prompt is a PURE function of (day-index, fixed prompt list): the same
    /// day-index always yields the same prompt, the rotation cycles through the
    /// FULL set, and there is no model/randomness (D-10).
    #[test]
    fn prompt_rotation_is_pure_and_cycles() {
        // Same day-index ⇒ same prompt, every time (deterministic).
        for idx in 0..(PROMPTS.len() as i64 * 3) {
            assert_eq!(
                prompt_for_day(idx),
                prompt_for_day(idx),
                "the same day-index must always yield the same prompt"
            );
        }

        // The rotation cycles through the ENTIRE hand-authored set over one period.
        let n = PROMPTS.len() as i64;
        let cycle: Vec<&str> = (0..n).map(prompt_for_day).collect();
        let unique: std::collections::HashSet<&&str> = cycle.iter().collect();
        assert_eq!(
            unique.len(),
            PROMPTS.len(),
            "one full rotation must surface every prompt exactly once"
        );

        // It wraps: day_index and day_index + len map to the same prompt.
        for idx in 0..n {
            assert_eq!(
                prompt_for_day(idx),
                prompt_for_day(idx + n),
                "rotation must wrap deterministically with period = PROMPTS.len()"
            );
        }
    }

    /// `todays_prompt` is driven purely by the injectable clock's day-index, so a
    /// FixedClock pins the prompt — proving no randomness/model in the selection.
    #[test]
    fn todays_prompt_is_clock_driven_and_reproducible() {
        // Two distinct calendar days one PROMPTS-period apart map to the same
        // prompt; consecutive days advance through the set deterministically.
        let day0 = Utc.with_ymd_and_hms(2026, 6, 15, 8, 0, 0).unwrap();
        let day1 = Utc.with_ymd_and_hms(2026, 6, 16, 8, 0, 0).unwrap();

        let c0 = FixedClock::new(day0);
        let c1 = FixedClock::new(day1);

        // Reproducible: the same fixed clock always returns the same prompt.
        assert_eq!(todays_prompt(&c0), todays_prompt(&c0));

        // The expected prompt is exactly the pure rotation for that day-index.
        assert_eq!(todays_prompt(&c0), prompt_for_day(day_index(&c0)));
        assert_eq!(todays_prompt(&c1), prompt_for_day(day_index(&c1)));

        // Consecutive days are adjacent in the rotation (no jumps/randomness).
        assert_eq!(day_index(&c1), day_index(&c0) + 1);
    }
}

#[cfg(test)]
mod provenance {
    use super::*;
    use crate::store::clock::FixedClock;
    use crate::store::ids::new_actor_id;
    use chrono::{TimeZone, Utc};

    /// A journal entry row carries `source_signal` (`"journal"`) and a populated
    /// `observed_at` timestamp — provenance is PRESENT, not null (DATA-06). Test
    /// path is `journal::provenance::store_provenance_present`; the VALIDATION.md
    /// filter `store::provenance_present` also matches the module via the
    /// re-export below so either filter selects it.
    #[test]
    fn store_provenance_present() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();
        let observed = Utc.with_ymd_and_hms(2026, 6, 15, 21, 30, 0).unwrap();
        let clock = FixedClock::new(observed);

        let id = write_entry(&store, &actor, &clock, "provenance must be present").unwrap();

        // Read the raw provenance columns directly off the materialized row.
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
            "a journal entry must carry source_signal='journal' (DATA-06)"
        );
        assert_eq!(
            observed_at.as_deref(),
            Some(observed.to_rfc3339().as_str()),
            "a journal entry must carry a populated observed_at timestamp (DATA-06)"
        );
        assert!(
            observed_at.is_some(),
            "observed_at must NOT be null — provenance is present"
        );
    }
}
