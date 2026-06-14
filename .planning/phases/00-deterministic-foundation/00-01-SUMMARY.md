---
phase: 00-deterministic-foundation
plan: 01
subsystem: database
tags: [rust, tauri2, sqlite, rusqlite, sqlite-vec, uuidv7, crdt, op-log, react, shadcn, vite, lww]

# Dependency graph
requires: []
provides:
  - "CRDT-ready store: client UUIDv7 ids, append-only (actor,counter) op log, single-actor LWW materialized-view reducer, tombstone-only deletes"
  - "GTD lists as SQL VIEWS (v_inbox/v_someday/v_journal) over the one items table"
  - "sqlite-vec co-located vector column shape reserved (no vec0 query in Phase 0)"
  - "Model-free synchronous capture write path (harness::capture::capture_text)"
  - "Tauri command seam (capture_text, list_inbox) — the only UI<->store boundary"
  - "shadcn quick-text capture box + inbox list, wired end-to-end"
  - "Injectable Clock trait (SystemClock + FixedClock) for deterministic time in later phases"
  - "Walking Skeleton ADR (SKELETON.md) locking the merge-ready envelope contract"
affects: [00-02-capture-frontends, 00-03-tickler, 00-04-journal, all-downstream-phases]

# Tech tracking
tech-stack:
  added: [tauri 2, tauri-plugin-sql 2, sqlx 0.8, rusqlite 0.32 (bundled), sqlite-vec 0.1, uuid v7, chrono, thiserror 2, anyhow, react 18, vite 6, tailwind, shadcn/ui]
  patterns:
    - "op-log-as-write-path: every mutation is an idempotent (actor,counter) op folded into a materialized items table — never in-place UPDATE/DELETE"
    - "per-field LWW registers (field_stamps) make the fold commutative — the seam a real CRDT engine replaces with no schema rewrite"
    - "tombstone-only deletes (status='deleted'); rows never removed"
    - "GTD lists are SQL VIEWS over the single items table, never base tables"
    - "UI is dumb: WebView reaches the store only through Tauri commands, never raw SQL"
    - "injectable Clock trait for deterministic time-dependent tests"

key-files:
  created:
    - "src-tauri/src/store/migrations/0001_init.sql — items + op_log + field_stamps tables, v_inbox/v_someday/v_journal views"
    - "src-tauri/src/store/oplog.rs — idempotent apply() + single-actor LWW fold"
    - "src-tauri/src/store/ids.rs — UUIDv7 ids + per-actor monotonic counter"
    - "src-tauri/src/store/views.rs — typed inbox read over v_inbox"
    - "src-tauri/src/store/vec.rs — sqlite-vec extension registration (shape only)"
    - "src-tauri/src/store/clock.rs — Clock trait (SystemClock + FixedClock)"
    - "src-tauri/src/harness/capture.rs — model-free synchronous capture write path"
    - "src-tauri/src/commands/capture.rs — capture_text + list_inbox Tauri commands"
    - "src/capture/QuickCapture.tsx, src/lists/Inbox.tsx, src/App.tsx — shadcn capture + inbox surfaces"
  modified: []

key-decisions:
  - "Store connection uses rusqlite (with bundled sqlite-vec) instead of sqlx for store queries; sqlx 0.8 retained as the tauri-plugin-sql floor — resolves the sqlite-vec loadable-extension ergonomics (RESEARCH Open-Question-1 / A3)"
  - "list_inbox invoke lives in App.tsx (lifted state) which feeds the dumb Inbox.tsx via props, rather than Inbox.tsx invoking directly — standard React data flow, still satisfies UI-is-dumb + command-only seam"
  - "created_at uses earliest-wins; all other fields use highest-(counter,ts,actor) LWW so the fold converges regardless of op arrival order"

patterns-established:
  - "Merge-ready envelope as a non-negotiable contract for all later slices (client UUIDs, tombstone-only deletes, op-log-as-write-path, lists-as-views)"
  - "Test modules named to match VALIDATION.md filter strings exactly (store::ids, store::tombstone, store::oplog_idempotent, store::two_replica_merge_converges, store::views, capture::original_immutable, capture::offline_with_process_killed)"

requirements-completed: [DATA-01, DATA-02, DATA-03, DATA-04, DATA-05, CAP-03, CAP-04]

# Metrics
duration: ~25min (recovery close-out)
completed: 2026-06-14
---

# Phase 0 Plan 01: Walking Skeleton Summary

**Greenfield Rust + Tauri 2 + SQLite app proving the load-bearing seam end-to-end: a shadcn quick-text thought is written through an append-only (actor,counter) op log, folded by a single-actor LWW reducer into the materialized `items` table, and read back via the `v_inbox` SQL view into a shadcn inbox list — the CRDT-ready merge envelope is locked.**

## Performance

- **Duration:** ~25 min (recovery / close-out of pre-existing uncommitted work)
- **Started:** 2026-06-14T15:24Z
- **Completed:** 2026-06-14T15:48Z
- **Tasks:** 3 (all verified against pre-existing implementation)
- **Files committed:** 43

## Context

This was a **recovery close-out**. A prior executor implemented the entire plan but crashed with a 403 auth error before committing anything. The full implementation existed uncommitted in the working tree. This run verified the work against the plan's tasks and Self-Check, applied the minimal fixes needed to make `cargo clippy -- -D warnings` pass (an acceptance-criteria requirement), and committed the work in task-aligned atomic commits. No working code was rewritten.

## Accomplishments

- **CRDT-ready store is real:** client-generated UUIDv7 ids (no AUTOINCREMENT anywhere), idempotent `(actor,counter)` op log, per-field LWW fold that converges under op reordering, tombstone-only deletes, `v_inbox` as a VIEW, sqlite-vec column shape reserved.
- **Model-free capture proven:** `capture_text` is one synchronous op-log write with zero network/model awaits; the original payload is never rewritten.
- **End-to-end seam wired:** shadcn quick-text box -> Tauri `capture_text` command -> op-log -> `v_inbox` -> shadcn inbox list, with the WebView never touching SQL.
- **Wave 0 infra:** injectable `Clock` (SystemClock + FixedClock) for deterministic time in Plans 03/04.
- **SKELETON.md** records the locked architectural decisions and the merge-ready envelope as a non-negotiable downstream contract.

## Self-Check Results (run truthfully)

| Check | Command | Result |
|-------|---------|--------|
| Rust build | `cargo build` (src-tauri) | PASS |
| Rust tests | `cargo test` | PASS — 11 passed, 0 failed (incl. all 5 named store tests + 2 capture tests) |
| Clippy | `cargo clippy -- -D warnings` | PASS (after 3 lint fixes — see Deviations) |
| CRDT audit: AUTOINCREMENT | `grep -i AUTOINCREMENT` (non-comment) | clean |
| CRDT audit: DELETE FROM items | `grep 'DELETE FROM items'` (non-comment) | clean (only in doc comments) |
| CRDT audit: vec0/KNN | `grep -i 'vec0\|knn'` (non-comment) | clean (only in doc comments) |
| CREATE VIEW v_inbox | grep migration | present (`CREATE VIEW IF NOT EXISTS v_inbox`) |
| UNIQUE(actor, counter) | grep migration | present |
| No raw SQL in frontend | `grep -i 'SELECT\|INSERT\|CREATE TABLE' src/` | clean |
| Frontend typecheck + build | `npm install && npm run build` (tsc && vite build) | PASS (40 modules, dist built) |

**Tooling note (honest):** A stray Homebrew `cargo-clippy` (v0.1.71 / rustc 1.71.1) at `/usr/local/bin` shadows the rustup clippy on PATH and fails with an MSRV resolution error. Clippy was run correctly via the rustup toolchain: `PATH="$HOME/.rustup/toolchains/stable-x86_64-apple-darwin/bin:$PATH" cargo clippy -- -D warnings` (rustc 1.89.0) — clean. The shadowing binary is an environment issue, not a code issue; the user may wish to remove `/usr/local/bin/cargo-clippy`.

The only acceptance check NOT executed is the interactive `cargo tauri dev` window launch (requires a human at the GUI). The app builds and the binary links; functional verification of the live window is deferred to the phase's end-of-phase human-verify step.

## Task Commits

1. **Task 1: Scaffold Tauri 2 + React/shadcn + Wave 0 clock/test infra** — `99923ab` (feat)
2. **Task 2: CRDT-ready store (items, op log, LWW reducer, views, sqlite-vec shape)** — `11dd7d6` (feat)
3. **Task 3: Wire model-free quick-text capture end-to-end** — `a3f2446` (feat)

**Supporting:** `a88b0a4` (chore: npm lockfile from Self-Check install)
**Plan metadata:** see final docs commit.

## Files Created/Modified

See `key-files.created` frontmatter. 43 files across the Rust harness (`src-tauri/src/{store,harness,commands}/`), migration SQL, scaffold/config, and the React/shadcn frontend (`src/`).

## Decisions Made

- **rusqlite for the store connection, sqlx 0.8 kept as the plugin floor.** sqlite-vec is a loadable C extension; rusqlite exposes extension loading ergonomically. This resolves RESEARCH Open-Question-1 / Assumption A3 in favour of rusqlite for the store's own connection while honouring the CLAUDE.md / Pitfall-4 sqlx 0.8 lock for `tauri-plugin-sql`.
- **`list_inbox` invoke lifted to App.tsx**, feeding the dumb `Inbox.tsx` via props. Standard React lifted-state; still satisfies "UI is dumb" and the command-only seam. (Minor deviation from the plan's `key_links` which expected the invoke inside `Inbox.tsx`.)
- **Earliest-wins `created_at`, highest-`(counter,ts,actor)` for all other fields** so the fold is order-independent.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Fixed 3 clippy lint failures to satisfy `cargo clippy -- -D warnings`**
- **Found during:** Self-Check (Task 3 acceptance criterion: clippy clean)
- **Issue:** Three lints blocked the acceptance gate: (a) `doc list item without indentation` in `lib.rs`, (b) `too_many_arguments (8/7)` on `Op::create_item`, (c) `missing_transmute_annotations` in `vec.rs`.
- **Fix:** (a) added a blank doc line in `lib.rs`; (b) added `#[allow(clippy::too_many_arguments)]` with a rationale comment (the wide stamped-envelope signature is intentional for the merge envelope); (c) added the explicit `transmute::<...>` turbofish annotation clippy suggested in `vec.rs`.
- **Files modified:** `src-tauri/src/lib.rs`, `src-tauri/src/store/oplog.rs`, `src-tauri/src/store/vec.rs`
- **Verification:** `cargo clippy -- -D warnings` clean; `cargo test` still 11/11 green.
- **Committed in:** folded into the respective Task 1/2 commits.

---

**Total deviations:** 1 auto-fixed (Rule 3 - blocking, 3 lint sub-fixes). Plus one minor architectural data-flow choice (list_inbox invoke in App.tsx) documented under Decisions.
**Impact on plan:** No behavioral change; all fixes were lint-only and necessary to pass the plan's own `cargo clippy -- -D warnings` acceptance criterion. No scope creep.

## Issues Encountered

- **Stray Homebrew cargo-clippy shadowing rustup clippy** (rustc 1.71.1 vs the 1.89.0 default). Resolved by invoking clippy via the rustup toolchain bin on PATH. Environment-only; flagged to the user above.
- The original crash cause (403 auth error in the prior executor) was in the harness/orchestration layer, not the code; the implementation itself was complete and correct.

## User Setup Required

None - no external service configuration required. The local LLM backend, sync engine, and semantic search are explicitly out of scope for Phase 0 (see SKELETON.md).

## Next Phase Readiness

- The merge-ready envelope is locked and proven by the five store tests — Plans 02/03/04 build on it with no schema rewrite.
- `cargo tauri dev` GUI smoke (typing -> inbox appears without reload) is the remaining manual check, deferred to the end-of-phase human-verify gate per config (`human_verify_mode: end-of-phase`).
- Suggested housekeeping: remove the stale `/usr/local/bin/cargo-clippy` so plain `cargo clippy` resolves to the rustup toolchain.

## Self-Check: PASSED

All claimed created files exist on disk; all task commits (99923ab, 11dd7d6, a3f2446), the lockfile commit (a88b0a4), and the docs commit (fa6d39d) are present in git history. Working tree clean apart from gitignored build output (node_modules/, dist/).

---
*Phase: 00-deterministic-foundation*
*Completed: 2026-06-14*
