-- Phase 1 Plan 03 — materialize the reserved sqlite-vec shape (D-09).
--
-- Phase 0 (store/vec.rs) deliberately RESERVED the co-located vector shape: it
-- loads the sqlite-vec loadable extension at connection open but creates NO
-- vec0 virtual table and issues NO KNN query. This migration is the additive
-- step that materializes that reserved shape so Phase 2 semantic search is a
-- query, not a schema migration.
--
-- Three invariants this DDL locks in:
--
--   * DIM IS LOCKED AT 512 (D-09). The `FLOAT[512]` literal below is COUPLED to
--     the Rust `EMBED_DIM` constant in `llm/backend.rs` (currently 512). They
--     MUST NEVER diverge: the embed verb asserts the returned vector length ==
--     EMBED_DIM before any write, and this table only accepts FLOAT[512] rows,
--     so a wrong dim fails LOUDLY and never silently corrupts the index
--     (Pitfall 4 / T-01-07). Changing the embedding dim is a single edit to
--     EMBED_DIM plus a new migration re-pointing this literal — never an ad-hoc
--     `512` elsewhere.
--
--   * THE VECTOR IS DERIVED-ONLY DATA. `vec_items` is a SEPARATE table keyed by
--     `item_id`; the one-shot backfill READS the immutable `items` captures and
--     writes ONLY here. It never mutates a capture and never emits an op against
--     a source item (DATA-01 / CAP-03 / D-10 / T-01-08).
--
--   * ADDITIVE + IDEMPOTENT. `IF NOT EXISTS` makes re-applying the migration (or
--     opening an already-migrated store) a no-op, mirroring the 0002/0003
--     additive-migration convention. No base `items` column is added or altered.

-- The reserved sqlite-vec shape: one derived embedding per item, dim FLOAT[512]
-- (== EMBED_DIM, D-09). `item_id` is the PRIMARY KEY so each source item has at
-- most one current vector (a re-run of the backfill upserts rather than dupes).
CREATE VIRTUAL TABLE IF NOT EXISTS vec_items USING vec0(
  item_id TEXT PRIMARY KEY,
  embedding FLOAT[512]
);
