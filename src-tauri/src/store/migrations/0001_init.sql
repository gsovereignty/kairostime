-- Phase 0 — Walking Skeleton schema.
--
-- The merge-ready envelope (DATA-02..05): client UUIDv7 ids, an append-only
-- (actor, counter) op log, a single materialized `items` table folded from the
-- log, tombstone-only deletes, and GTD lists as VIEWS over `items`.
--
-- Invariants enforced here (CRDT-ready, Pitfall 2):
--   * NO AUTOINCREMENT anywhere — all ids are client-generated UUIDv7 TEXT.
--   * NO integer-position ordering — lists order by created_at (time-ordered id).
--   * Deletes are a `status='deleted'` tombstone; rows are never removed.

PRAGMA foreign_keys = ON;

-- The materialized current state, folded from op_log. One row per item.
CREATE TABLE IF NOT EXISTS items (
  id              TEXT PRIMARY KEY,            -- client UUIDv7 (DATA-02)
  kind            TEXT NOT NULL,               -- task|note|project|reference|goal|fragment|journal|capture
  status          TEXT NOT NULL,               -- active|deferred|done|deleted (tombstone, DATA-03)
  created_at      TEXT NOT NULL,               -- ISO-8601
  source          TEXT NOT NULL,               -- hotkey|quicktext|voice|sweep|journal (provenance)
  project_id      TEXT,                        -- self-reference for the leverage chain (later phases)
  payload         TEXT NOT NULL DEFAULT '{}',  -- type-specific JSON
  -- provenance / versioning foundations (D-12, DATA-06), reserved now:
  observed_at     TEXT,
  source_signal   TEXT,
  supersedes      TEXT,
  -- single-actor LWW bookkeeping: the (counter, ts, actor) of the last applied
  -- op, used as the per-row last-writer-wins stamp. `updated_ts` carries the
  -- WINNING op's wall-clock ts (the documented tiebreak) — NOT `created_at`, so
  -- the fold is commutative regardless of op-arrival order (two-replica merge).
  updated_actor   TEXT NOT NULL,
  updated_counter INTEGER NOT NULL,
  updated_ts      TEXT NOT NULL
);

-- The append-only op log. Every mutation is appended here first, then folded
-- into `items`. (actor, counter) is unique → applying an op twice is a no-op
-- (idempotency, DATA-04).
CREATE TABLE IF NOT EXISTS op_log (
  op_id   TEXT PRIMARY KEY,   -- UUIDv7 per op, globally unique + idempotent
  actor   TEXT NOT NULL,      -- this device/replica id (stable, client-generated)
  counter INTEGER NOT NULL,   -- monotonic per-actor Lamport-ish counter
  ts      TEXT NOT NULL,      -- wall-clock ISO-8601 (LWW tiebreak / audit)
  target  TEXT NOT NULL,      -- item id this op mutates
  change  TEXT NOT NULL,      -- JSON: {op:"create_item"|"set_field"|"set_status"|"resurface", ...}
  UNIQUE(actor, counter)      -- idempotency key
);

CREATE INDEX IF NOT EXISTS idx_op_log_target ON op_log(target);

-- Per-field LWW register. Each (item, field) keeps the (counter, ts, actor) of
-- the winning write so the fold is commutative field-by-field — folding two op
-- streams in either order yields identical `items` state (DATA-04, Pitfall 2).
-- This is the seam a real CRDT engine (Loro) replaces later WITHOUT a schema
-- rewrite: today it is single-actor LWW; tomorrow the same registers become
-- per-field CRDT registers.
CREATE TABLE IF NOT EXISTS field_stamps (
  item_id TEXT NOT NULL,
  field   TEXT NOT NULL,
  counter INTEGER NOT NULL,
  ts      TEXT NOT NULL,
  actor   TEXT NOT NULL,
  PRIMARY KEY (item_id, field)
);

-- GTD lists are VIEWS over `items`, never separate tables (DATA-05).
-- Inbox = active captures, time-ordered.
CREATE VIEW IF NOT EXISTS v_inbox AS
  SELECT * FROM items
  WHERE kind = 'capture' AND status = 'active'
  ORDER BY created_at;

-- Someday/Maybe = deferred tasks/fragments (tickled back later, TICK-04).
CREATE VIEW IF NOT EXISTS v_someday AS
  SELECT * FROM items
  WHERE kind IN ('task', 'fragment') AND status = 'deferred'
  ORDER BY created_at;

-- Journal = re-readable journal entries, newest first.
CREATE VIEW IF NOT EXISTS v_journal AS
  SELECT * FROM items
  WHERE kind = 'journal' AND status != 'deleted'
  ORDER BY created_at DESC;
