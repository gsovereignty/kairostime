-- Phase 0 Plan 04 — the silent journal + dossier/retention SUBSTRATE.
--
-- Schema + documented policy ONLY (D-12): NO retention sweep, NO belief-writing
-- machinery, NO model. This migration lays the expensive-to-retrofit foundations
-- so a correctable model-of-user can be carried later WITHOUT a memory migration
-- (RESEARCH Pitfall 3):
--
--   * Provenance / versioning (DATA-06): REUSED from 0001 — the `observed_at`,
--     `source_signal`, and `supersedes` columns are already reserved on `items`.
--     This migration deliberately does NOT re-add them; journal entries simply
--     populate `source_signal='journal'` + `observed_at` through the op log.
--   * Structural separation of STATED VALUES vs OBSERVED BEHAVIOR (D-12): modeled
--     as a DISTINCT `kind='value'` (a thing the user explicitly STATES matters)
--     versus behavior-derived items (e.g. captures/journal entries — what the
--     user actually DID/SAID). The gap is EXPRESSIBLE in the schema now via the
--     distinct kind + its own read view, with NO computation that fills it. The
--     dossier/belief-writing engine is a later phase.
--
-- No new base table — both concerns live over the single `items` table (DATA-05),
-- exposed as VIEWS, consistent with v_inbox/v_someday/v_calendar.

-- Re-readable journal entries (REFL-02), newest first. v_journal was first
-- declared in 0001; redefine it here to the canonical view pattern used by the
-- tickler migration (DROP + CREATE, status-tombstone-aware) so the journal read
-- surface lives with the journal substrate and stays consistent if the items
-- shape evolves. A journal entry is `kind='journal'`; its verbatim text lives in
-- `payload.text`; provenance (`source_signal`, `observed_at`) is populated per row.
DROP VIEW IF EXISTS v_journal;
CREATE VIEW v_journal AS
  SELECT * FROM items
  WHERE kind = 'journal'
    AND status != 'deleted'
  ORDER BY created_at DESC;

-- D-12 foundation — STATED VALUES as a DISTINCT concern from observed behavior.
-- A `kind='value'` item is something the user explicitly states matters (a stated
-- value); journal entries / captures are observed behavior (what they actually
-- said/did). Separating them STRUCTURALLY now means the later dossier can compare
-- "what you said matters" against "what you actually do" with NO schema rewrite.
-- This view only READS the stated-values surface; nothing writes beliefs here and
-- no value-vs-behavior reconciliation is computed this phase (schema-only, D-12).
CREATE VIEW IF NOT EXISTS v_values AS
  SELECT * FROM items
  WHERE kind = 'value'
    AND status != 'deleted'
  ORDER BY created_at DESC;
