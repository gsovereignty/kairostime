---
phase: 01-model-harness
plan: 03
subsystem: llm
tags: [sqlite-vec, vec0, embeddings, embed-dim, backfill, derived-only, immutability, matryoshka]

# Dependency graph
requires:
  - phase: 01-model-harness
    plan: 01
    provides: "EMBED_DIM=512 single source of truth, the LlmBackend trait + LlmError::DimMismatch + LlmConfig.embed (separate embed backend), the StubBackend model-free double, and the empty llm/embed.rs placeholder this plan fills without touching any mod.rs"
  - phase: 00-foundation
    provides: "the op-log-backed Store (Store::apply/open_in_memory, conn Mutex pattern), the additive-migration convention (0002/0003 header-comment + IF NOT EXISTS), the sqlite-vec auto-extension reservation in store/vec.rs (shape reserved, no vec0 table in Phase 0), and the capture immutability discipline the backfill preserves"
provides:
  - "Migration 0004: the reserved sqlite-vec vec0 table materialized — vec_items(item_id TEXT PRIMARY KEY, embedding FLOAT[512]), FLOAT[512] coupled-by-comment to EMBED_DIM (D-09)"
  - "embed(backend, text) verb: enforces EMBED_DIM (truncates oversized via Matryoshka, errors undersized) BEFORE any vector reaches the index (Pitfall 4 / T-01-07)"
  - "Store::insert_embedding(item_id, &[f32]): EMBED_DIM-asserted, parameterized LE-f32-blob insert into vec_items; delete-then-insert upsert on item_id; derived-only, never mutates captures (T-01-08)"
  - "Store::items_to_embed(): read-only (id, text) enumeration over non-deleted items, the backfill's read set"
  - "embed::backfill(store, backend): one-shot read-set -> embed -> write-derived driver; emits NO op, never mutates a capture, idempotent re-run (D-10 / DATA-01 / CAP-03)"
  - "StoreError::DimMismatch: the storage-boundary dim guard (defense-in-depth alongside the verb assert)"
affects: [01-04-eval-cli, 01-06-package-legitimacy, phase-02-clarify-organize, phase-02-semantic-search]

# Tech tracking
tech-stack:
  added: []
  patterns: ["EMBED_DIM single source couples the vec0 DDL literal + the embed verb assert + the insert-helper assert (three coupled guards, one constant)", "derived-only write: vectors live in a SEPARATE vec_items table; the backfill emits NO op and never mutates a capture", "backfill mirrors tickler::sweep read-set -> loop -> write-derived shape", "Matryoshka consistent-truncation rule for oversized embeddings (leading slice is a valid lower-dim embedding, applied identically at index and query time)", "vec0 delete-then-insert for upsert semantics (vec0 honours neither UPSERT nor INSERT OR REPLACE on the PK)", "sqlite-vec auto-extension registered BEFORE Connection::open (the hook fires at open, not retroactively)"]

key-files:
  created:
    - "src-tauri/src/store/migrations/0004_vec_backfill.sql"
  modified:
    - "src-tauri/src/store/mod.rs"
    - "src-tauri/src/store/vec.rs"
    - "src-tauri/src/llm/embed.rs"

key-decisions:
  - "Migration 0004 materializes the vec0 shape Phase 0 deliberately reserved: vec_items(item_id TEXT PRIMARY KEY, embedding FLOAT[512]); the FLOAT[512] literal is coupled-by-comment to the Rust EMBED_DIM constant (D-09 / Pitfall 4 / T-01-07) — changing the dim is one EMBED_DIM edit + a new migration, never an ad-hoc 512 elsewhere"
  - "The embed verb truncates an OVERSIZED vector to the leading EMBED_DIM dims (Matryoshka consistent-truncation rule — some /v1/embeddings servers ignore the dimensions param and return native width, e.g. EmbeddingGemma-308M = 768) and errors LOUDLY on an UNDERSIZED vector (LlmError::DimMismatch); never silently corrupts the index"
  - "The vector is DERIVED-ONLY: vec_items is a separate table keyed by item_id; the backfill READS the immutable items captures and writes ONLY there — it emits NO op and never mutates a source item (D-10 / DATA-01 / CAP-03 / T-01-08)"
  - "vec0 honours neither UPSERT (ON CONFLICT DO UPDATE) nor INSERT OR REPLACE conflict resolution on the PRIMARY KEY (both raise UNIQUE-constraint) — insert_embedding uses explicit delete-then-insert to get upsert semantics on item_id, so the one-shot backfill is safe to re-run (idempotent)"
  - "sqlite-vec auto-extension must be registered BEFORE Connection::open (sqlite3_auto_extension fires its hook at open, not retroactively) — register() lost its &conn arg and moved ahead of the open call in Store::open/open_in_memory, else vec0 is 'no such module' on the live handle"
  - "Added StoreError::DimMismatch so the dim guard exists at the STORAGE boundary too (defense-in-depth): both the verb (LlmError::DimMismatch) and the insert helper (StoreError::DimMismatch) reject a wrong dim before it reaches the index"
  - "embed::backfill returns anyhow::Result at the operator-facing orchestration boundary (PATTERNS Shared Patterns); the per-vector dim enforcement uses the typed LlmError/StoreError beneath it"

patterns-established:
  - "Three coupled dim guards, one constant: the vec0 DDL FLOAT[512] literal, the embed verb assert, and the insert-helper assert all key off EMBED_DIM — a wrong dim fails loudly at every layer (D-09 / Pitfall 4)"
  - "Derived-only write discipline: vectors are derived data in a separate table; the backfill never emits an op and never mutates a capture (the storage analog of the router's derived-items rule)"
  - "Backfill mirrors the tickler sweep: read-set -> loop -> write-derived, model-free testable against the StubBackend"

requirements-completed: [MODEL-06]

# Metrics
duration: ~5min
completed: 2026-06-15
---

# Phase 01 Plan 03: Embedding Storage Path Summary

**The on-device embedding storage path as a vertical slice: migration 0004 materializes the sqlite-vec vec0 table Phase 0 reserved (dim FLOAT[512] coupled to EMBED_DIM), an embed verb enforces the dim before any write (truncate oversized via Matryoshka, error undersized), and a one-shot backfill reads the immutable captures and writes ONLY derived vectors — never mutating a capture, never emitting an op — all model-free against the StubBackend.**

## Performance

- **Duration:** ~5 min (close-out by a follow-up agent; the three implementation commits landed 17:32–17:37 in the prior session)
- **Completed:** 2026-06-15
- **Tasks:** 3
- **Files modified:** 4 (1 created, 3 modified)

## Accomplishments
- Authored `src-tauri/src/store/migrations/0004_vec_backfill.sql` mirroring the 0002/0003 additive-migration header convention: it materializes the `vec_items` vec0 virtual table (`item_id TEXT PRIMARY KEY, embedding FLOAT[512]`), documents that `FLOAT[512]` is COUPLED to the Rust `EMBED_DIM` constant (D-09 / Pitfall 4 / T-01-07), that the vector is DERIVED-ONLY data (DATA-01 / CAP-03 / D-10 / T-01-08), and that `IF NOT EXISTS` keeps re-application a no-op.
- Registered `MIGRATION_0004` in `store/mod.rs` (`include_str!` const + `execute_batch` in `init()` after 0003); store opens clean with the reserved shape materialized.
- Filled the body of `llm/embed.rs`: the `embed(backend, text)` verb enforces the EMBED_DIM coupling BEFORE any vector reaches the index — it truncates an oversized vector to the leading EMBED_DIM dims (Matryoshka, applied consistently at index and query time) and errors LOUDLY on an undersized vector (`LlmError::DimMismatch`). On-device only (localhost `/v1/embeddings`); no remote path (D-05 / MODEL-06 / T-01-09).
- Added `Store::insert_embedding(item_id, &[f32])`: an EMBED_DIM-asserted, parameterized LE-f32-blob insert into `vec_items` (no string-formatted SQL), with delete-then-insert upsert semantics on `item_id`. The vector is derived data — it writes ONLY to `vec_items` and never mutates a capture (T-01-08).
- Added `Store::items_to_embed()`: a read-only `(id, text)` enumeration over non-deleted items (the backfill's read set, mirroring `deferred_due`'s shape).
- Built `embed::backfill(store, backend)`: a one-shot read-set → loop → write-derived driver mirroring `tickler::sweep`, returning the count embedded. It emits NO op against any source item and never touches the op log — the original captures stay immutable (D-10).
- Full model-free suite green (39 passed, 0 failed), including `store::vec_table_exists_at_dim_512`, `store::vec_insert_round_trips`, `llm::embed::embed_dim_is_512::embed_dim_is_512`, `llm::embed::backfill_writes_only_derived::backfill_writes_only_derived`, and `llm::embed::backfill_is_idempotent_or_documented::backfill_is_idempotent_or_documented`. No `mod.rs` of the `llm/` tree was edited (parallel-safe with Plan 02).

## Task Commits

Each task was committed atomically:

1. **Task 1: Migration 0004 — vec0 table at dim 512 (D-09) + register it** — `a11b6cc` (feat)
2. **Task 2: vec insert helper + embed verb with dim==512 assert** — `bd7c9ca` (feat)
3. **Task 3: One-shot backfill — read items, embed, write ONLY derived vectors (D-10)** — `52628e6` (feat)

_TDD note: tasks are tagged `tdd="true"` but `workflow.tdd_mode` is **false** in config.json, so the RED/GREEN gate is inactive for this phase. Each task's behavior tests are committed in the same `feat` commit as the code they pin (consistent with Plans 01 and 02). See TDD Gate Compliance below._

## Files Created/Modified
- `src-tauri/src/store/migrations/0004_vec_backfill.sql` — created; materializes the reserved `vec_items` vec0 table at `FLOAT[512]`, coupled-by-comment to EMBED_DIM (D-09).
- `src-tauri/src/store/mod.rs` — `MIGRATION_0004` const + `execute_batch` in `init()` after 0003; `StoreError::DimMismatch` variant; `register()` call moved ahead of `Connection::open` (auto-extension ordering fix); `vec_table_exists_at_dim_512` test module.
- `src-tauri/src/store/vec.rs` — `register()` signature changed to drop `&conn` (auto-extension hook fires at open); `Store::insert_embedding` (EMBED_DIM-asserted, parameterized, delete-then-insert upsert) + `Store::items_to_embed` (read set); `vec_insert_round_trips` test module.
- `src-tauri/src/llm/embed.rs` — filled the placeholder body: the `embed` verb (Matryoshka truncate-oversized / error-undersized) and the `backfill` driver (derived-only, no op, idempotent) + three behavior test modules.

## Decisions Made
- Coupled the migration's `FLOAT[512]` literal to `EMBED_DIM` by comment so the dim lives in exactly one Rust constant; the embed verb assert, the insert-helper assert, and the DDL all key off it (D-09 / Pitfall 4).
- Chose Matryoshka consistent-truncation for oversized vectors (leading slice is a valid lower-dim embedding) and a loud `DimMismatch` for undersized — a server that ignores the `dimensions` param (e.g. EmbeddingGemma-308M's native 768) still yields a correct 512-dim index, while a genuinely too-small vector never silently corrupts it.
- Wrote vectors as little-endian `f32` byte blobs (sqlite-vec's native `FLOAT[N]` input) via a parameterized statement — no string-formatted SQL on the insert path.
- Used `anyhow::Result` at the `backfill` orchestration boundary; the typed `LlmError`/`StoreError` dim guards sit beneath it.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] sqlite-vec auto-extension must be registered BEFORE Connection::open**
- **Found during:** Task 1 (migration 0004 — the vec0 `CREATE VIRTUAL TABLE` failed)
- **Issue:** Phase 0 reserved the shape by calling `vec::register(&conn)` AFTER `Connection::open` inside `init()`. `sqlite3_auto_extension` registers a hook that fires when a connection is *opened* — it does NOT retroactively initialise an already-open handle. So when migration 0004 first issued `CREATE VIRTUAL TABLE ... USING vec0(...)`, the live handle reported "no such module: vec0" and the store failed to open.
- **Fix:** Changed `register()` to take no `&conn` argument (it only installs the global auto-extension hook) and moved the `vec::register()?` call AHEAD of `Connection::open`/`Connection::open_in_memory` in `Store::open`/`Store::open_in_memory`. Documented the ordering requirement on `register()`. This is an ordering correction on existing Phase 0 code, not a new dependency or behavior.
- **Files modified:** src-tauri/src/store/mod.rs, src-tauri/src/store/vec.rs
- **Verification:** `cargo test --lib store::vec_table_exists_at_dim_512` green (store opens clean, vec0 table exists).
- **Committed in:** a11b6cc (Task 1 commit)

**2. [Rule 1 - Bug] vec0 honours neither UPSERT nor INSERT OR REPLACE on the PRIMARY KEY**
- **Found during:** Task 2/Task 3 (making the one-shot backfill safe to re-run)
- **Issue:** The plan called for an upserting insert so a backfill re-run does not corrupt the index. `INSERT OR REPLACE` (and `ON CONFLICT DO UPDATE`) on the vec0 `item_id` PRIMARY KEY raise a UNIQUE-constraint error rather than replacing — vec0 does not implement those conflict-resolution paths.
- **Fix:** `insert_embedding` does an explicit `DELETE FROM vec_items WHERE item_id = ?1` then `INSERT`, giving upsert semantics on `item_id`. `backfill_is_idempotent_or_documented` proves a re-run keeps the vector count stable and never panics.
- **Files modified:** src-tauri/src/store/vec.rs
- **Verification:** `cargo test --lib llm::embed::backfill_is_idempotent_or_documented` green.
- **Committed in:** bd7c9ca (helper) / 52628e6 (backfill re-run proof)

**3. [Rule 2 - Missing guard] storage-boundary dim guard (StoreError::DimMismatch)**
- **Found during:** Task 2 (the insert helper's dim assert)
- **Issue:** The verb-level `LlmError::DimMismatch` guards the model→harness boundary, but `insert_embedding` is also reachable directly (and from the backfill) — without a guard at the storage boundary, a wrong-dim vector handed straight to the helper could reach the index.
- **Fix:** Added `StoreError::DimMismatch { expected, got }` and asserted `embedding.len() == EMBED_DIM` in `insert_embedding` before the write (defense-in-depth: dim is guarded at both the verb and the storage boundary, per the T-01-07 mitigation).
- **Files modified:** src-tauri/src/store/mod.rs, src-tauri/src/store/vec.rs
- **Verification:** `vec_insert_round_trips` asserts a 768-dim vector errors with `StoreError::DimMismatch` and never lands (count == 0).
- **Committed in:** bd7c9ca (Task 2 commit)

### Test-Path Filter Note (documented, not auto-fixed)

The no-mod.rs constraint forces the `llm/embed.rs` behavior tests to live in named submodules inside their own file, so Rust resolves them at a doubled segment: `llm::embed::embed_dim_is_512::embed_dim_is_512`, `llm::embed::backfill_writes_only_derived::backfill_writes_only_derived`, and `llm::embed::backfill_is_idempotent_or_documented::backfill_is_idempotent_or_documented`. All required behavior tests EXIST, are named per the plan, and PASS; the plan's broad `llm::embed::` verification filter matches them (consistent with the Plan 02 note). The `store::` tests resolve at exactly `store::vec_table_exists_at_dim_512` and `store::vec_insert_round_trips` as the plan's filters specify.

---

**Total deviations:** 3 auto-fixed (1 blocking ordering fix, 1 bug, 1 missing storage-boundary guard) + 1 documented test-path note.
**Impact on plan:** All necessary for a correct, dim-safe, re-runnable embedding storage path. No scope creep — no new dependency, no new base table (vec_items is the additive reserved shape), no architectural change, no mod.rs edited.

## TDD Gate Compliance

Tasks are tagged `tdd="true"`, but `workflow.tdd_mode` is **false** in config.json, so the plan-level RED/GREEN/REFACTOR gate and the MVP+TDD runtime gate are inactive for this phase. Each task's behavior tests are committed in the same `feat` commit as the code they pin. No separate `test(...)` RED commit precedes the `feat(...)` commits — expected given `tdd_mode: false` (consistent with Plans 01 and 02).

## Issues Encountered
- None beyond the three auto-fixed deviations and the documented test-path note above. The prior execution agent completed all three implementation commits but crashed on an API error before writing this SUMMARY and updating tracking; this close-out re-confirmed the build (`cargo build --lib` clean) and the full suite (`cargo test --lib` → 39 passed) before documenting, and made no source changes.

## User Setup Required
None — no external service configuration. The suite is model-free (the embed verb and backfill are exercised against the `StubBackend` / a hand-built `FixedLenBackend`; no network, no model). The four [ASSUMED] crates (async-openai, jsonschema, async-trait, clap) from Plan 01 remain a blocking-human package-legitimacy checkpoint in Plan 06 BEFORE any LIVE model use; this plan adds no new dependency and exercises no live embedding server.

## Threat Surface Notes
- T-01-07 (tampering, embedding dimension drift): mitigated — EMBED_DIM is the single source coupling the DDL `FLOAT[512]` literal, the embed verb assert, and the `insert_embedding` assert; `embed_dim_is_512` and `vec_insert_round_trips` prove a wrong dim fails loudly (truncate oversized / error undersized) and never reaches the index.
- T-01-08 (tampering, backfill mutating captures): mitigated — the backfill writes ONLY to `vec_items` and emits no op; `backfill_writes_only_derived` asserts the op_log count and the items' materialized payloads are byte-identical after the run (DATA-01 / CAP-03 / D-10).
- T-01-09 (info disclosure, embedding leaves device): mitigated — the embed verb targets the configured localhost `/v1/embeddings` backend only; no remote path is built (D-05 / MODEL-06).
- No NEW security surface beyond the plan's threat_model: `vec_items` is the additive reserved shape (not a new base `items` column or table at a trust boundary); no network is enabled in this plan's exercised paths.

## Next Phase Readiness
- Plan 04 (eval CLI + gate): no overlap with this plan's files; the parse scorer/gold seams from Plan 02 are what it consumes.
- Plan 06 (live verify): the live embedding backfill row + package-legitimacy gate exercise this plan's `embed`/`backfill` against a real localhost `/v1/embeddings` server — the dim-coupling guards (truncate/error) are ready for the real EmbeddingGemma native-width case.
- Phase 2 (semantic search): the `vec_items` shape is materialized, so semantic search is now a KNN QUERY, not a schema migration. The query MUST apply the SAME Matryoshka truncation rule (leading EMBED_DIM dims) at query time that `embed` applies at index time, so the stored and queried spaces match.

---
*Phase: 01-model-harness*
*Completed: 2026-06-15*

## Self-Check: PASSED

- FOUND: src-tauri/src/store/migrations/0004_vec_backfill.sql, store/mod.rs, store/vec.rs, llm/embed.rs, 01-03-SUMMARY.md
- FOUND commit a11b6cc (Task 1)
- FOUND commit bd7c9ca (Task 2)
- FOUND commit 52628e6 (Task 3)
- Full model-free suite green: `cargo build --lib` clean; `cargo test --lib` 39 passed, 0 failed (incl. vec_table_exists_at_dim_512, vec_insert_round_trips, embed_dim_is_512, backfill_writes_only_derived, backfill_is_idempotent_or_documented); no llm/ mod.rs edited.
