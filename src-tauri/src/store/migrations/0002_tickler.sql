-- Phase 0 Plan 03 — the deterministic tickler over the ONE items store.
--
-- This migration adds NO new base table. It models two DISTINCT concerns over
-- the single `items` table (D-08, DATA-05) and exposes them as VIEWS:
--
--   * Soft tickler defer (reversible): an item carrying `defer_until` with
--     `status='deferred'`, in the deferrable kind set (task|fragment). The daily
--     sweep silently resurfaces these once due (D-07). Someday/Maybe items
--     participate (TICK-04).
--   * Hard calendar commitment: a DISTINCT `kind='calendar'` whose payload
--     carries the fixed time commitment (e.g. `start`/`end`). The sweep NEVER
--     touches it; it renders in its OWN view, visibly separate from the tickler
--     (TICK-03).
--
-- The distinction lives in `kind`/`payload` + which view renders them — NOT a
-- soft/hard boolean on one field. Both still live over the one store (DATA-05).

-- TICK-01: `defer_until` is a first-class column on every item, so any item can
-- be deferred. ISO-8601 date/datetime TEXT; NULL = not deferred. Reused as the
-- soft tickler concern; the hard calendar concern uses payload time fields.
ALTER TABLE items ADD COLUMN defer_until TEXT;

-- Someday/Maybe = soft tickler-deferred items in the deferrable kind set, the
-- exact set the sweep can resurface (TICK-04). A deferred item with a due/overdue
-- `defer_until` is resurface-eligible; this view is the read surface for the UI.
-- (The pre-existing v_someday from 0001 filtered by status only; this redefines
-- it to surface the defer_until the tickler concern needs. Distinct from the
-- hard calendar by kind + the presence of defer_until.)
DROP VIEW IF EXISTS v_someday;
CREATE VIEW v_someday AS
  SELECT * FROM items
  WHERE kind IN ('task', 'fragment')
    AND status = 'deferred'
  ORDER BY COALESCE(defer_until, created_at);

-- Resurfaced tickler items must reappear in the inbox (D-07). The 0001 v_inbox
-- only surfaced active captures; redefine it to ALSO include any active item
-- flagged `resurfaced` in its payload (a tickled-back task/fragment), so a swept
-- item silently shows up on the next inbox visit regardless of its kind.
DROP VIEW IF EXISTS v_inbox;
CREATE VIEW v_inbox AS
  SELECT * FROM items
  WHERE status = 'active'
    AND (
      kind = 'capture'
      OR json_extract(payload, '$.resurfaced') = 1
    )
  ORDER BY created_at;

-- Hard calendar landscape = the distinct calendar-commitment kind, never touched
-- by the tickler sweep. Distinct view so the calendar is visibly separate from
-- the soft tickler (TICK-03, D-08).
CREATE VIEW IF NOT EXISTS v_calendar AS
  SELECT * FROM items
  WHERE kind = 'calendar'
    AND status != 'deleted'
  ORDER BY created_at;
