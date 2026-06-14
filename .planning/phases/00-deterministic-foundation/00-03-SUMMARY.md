---
phase: 00-deterministic-foundation
plan: 03
subsystem: tickler
tags: [rust, tauri2, sqlite, rusqlite, op-log, lww, tickler, defer, resurface, react, shadcn, deterministic, fixed-clock]

# Dependency graph
requires:
  - "00-01 — CRDT-ready store (items, op log, LWW reducer, v_inbox/v_someday views, injectable Clock)"
provides:
  - "defer_until column on every item (TICK-01) + set_field op-log path for it"
  - "Soft tickler defer vs hard calendar commitment as DISTINCT concerns over the one items table (D-08): kind='calendar' + v_someday/v_calendar views, NOT a soft/hard boolean"
  - "Deterministic daily sweep (harness::tickler::sweep) emitting silent resurface ops (D-07), idempotent + clock-deterministic"
  - "Resurface op now marks payload resurfaced=true AND flips status to active; v_inbox surfaces resurfaced items so swept items reappear silently"
  - "D-09 triggers: first-open-per-day catch-up + hourly tokio timer guarded by an in-memory last_swept date"
  - "Tauri commands run_sweep / list_someday / list_calendar (the UI↔tickler seam)"
  - "Dumb shadcn Someday.tsx + Calendar.tsx surfaces reading their views via commands"
affects: [00-04-journal, all-downstream-phases]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "tickler-sweep-as-op-log-writer: the sweep emits one resurface op per due item through store.apply() — never an in-place UPDATE/DELETE (preserves the merge-ready envelope, T-00-11)"
    - "soft/hard distinction lives in kind + payload + which view renders, never a boolean flag (D-08)"
    - "deterministic sweep against the injectable Clock: same items + same clock = same resurfaced set; idempotent re-run via (actor, counter) and the deferred->active status transition"
    - "local runtime bookkeeping (last_swept date) held in-memory in AppState, NOT in a synced items table — the merge discipline applies to item data only"

key-files:
  created:
    - "src-tauri/src/store/migrations/0002_tickler.sql — defer_until column, v_someday/v_calendar views, v_inbox redefined to include resurfaced items"
    - "src-tauri/src/harness/tickler.rs — deferred_due() eligible-set query + sweep() + the four tickler tests"
    - "src-tauri/src/commands/tickler.rs — run_sweep / list_someday / list_calendar commands"
    - "src/lists/Someday.tsx — shadcn soft-tickler Someday/Maybe surface"
    - "src/lists/Calendar.tsx — shadcn hard-calendar surface, distinct from the tickler"
  modified:
    - "src-tauri/src/store/mod.rs — apply migration 0002"
    - "src-tauri/src/store/item.rs — add Kind::Calendar"
    - "src-tauri/src/store/oplog.rs — defer_until in set_field allow-list; Resurface marks payload resurfaced=true; Op::set_field + Op::resurface constructors"
    - "src-tauri/src/store/views.rs — SomedayRow/CalendarRow + list_someday/list_calendar reads"
    - "src-tauri/src/harness/mod.rs — register tickler module"
    - "src-tauri/src/commands/mod.rs — register tickler commands; AppState.last_swept field"
    - "src-tauri/src/lib.rs — D-09 first-open + timer triggers, sweep_if_new_day, command registration"

key-decisions:
  - "Reused the existing defer_until concept as a real column added in 0002 (it was referenced in 0001 comments but never created); soft tickler = deferrable kind + status='deferred' + defer_until"
  - "Hard calendar = distinct Kind::Calendar with time fields in payload; the sweep's deferred_due query only selects SOFT_TICKLER_KINDS (task|fragment), so calendar items are excluded by construction (D-08)"
  - "v_inbox redefined to surface active captures OR active items flagged payload.resurfaced — so a tickled-back task/fragment reappears in the inbox without being kind='capture' (Rule 2 correctness: the resurface must actually land in the inbox per D-07)"
  - "last_swept tracked in-memory in AppState (Mutex<Option<String>>) rather than a SQL meta table — avoids adding a base table to 0002 (keeps the D-08/DATA-05 'no new base table' invariant the Task 1 grep asserts) and is sufficient local bookkeeping"
  - "Daily timer uses a 1-hour tokio interval; sweep_if_new_day guards so the sweep runs at most once per calendar day even though the timer fires hourly"

requirements-completed: [TICK-01, TICK-02, TICK-03, TICK-04]

# Metrics
duration: ~20min
completed: 2026-06-15
---

# Phase 0 Plan 03: Deterministic Tickler Summary

**A deterministic, model-free daily tickler over the Plan 01 store: any item can carry `defer_until`; a clock-deterministic sweep silently resurfaces due soft-deferred items (task/fragment) back into the inbox flagged `resurfaced` (D-07) on first app-open per day plus an hourly timer (D-09), while hard calendar commitments (`kind='calendar'`) remain a DISTINCT concern the sweep never touches and render in their own `v_calendar` view (D-08) — proven by four fixed-clock tests.**

## Performance

- **Duration:** ~20 min
- **Completed:** 2026-06-15
- **Tasks:** 2 (both TDD, both verified)
- **Files:** 5 created, 7 modified

## Accomplishments

- **defer_until is real (TICK-01):** added as a first-class column in migration 0002 (the 0001 schema only referenced it in comments) plus a `set_field` op-log path, so any item can be deferred through the append-only envelope.
- **Soft vs hard as distinct concerns (TICK-03, D-08):** `Kind::Calendar` is a distinct kind with time fields in payload; `v_someday` surfaces soft tickler defers (deferrable kinds + `defer_until` + `status='deferred'`), `v_calendar` surfaces hard commitments. Neither leaks into the other's view — no soft/hard boolean anywhere. No new base table; both live over the one `items` table.
- **Deterministic silent sweep (TICK-02, D-07):** `harness::tickler::sweep` selects the eligible deferred set as of `clock.today()` and emits one `resurface` op per item through `store.apply()` — flipping status to `active` and marking `payload.resurfaced=true`, silently. No notification, no `DELETE FROM`, no in-place mutation. Idempotent and clock-deterministic: re-running resurfaces nothing new and leaves `items` byte-identical.
- **Someday/Maybe tickled back (TICK-04):** fragments/tasks with a due `defer_until` are in the resurface-eligible set; calendar commitments never are.
- **D-09 triggers wired:** first-open-per-day catch-up + an hourly tokio timer in `lib.rs`, both guarded by an in-memory `last_swept` date so the sweep runs at most once per calendar day.
- **Inbox actually receives resurfaced items:** `v_inbox` redefined to also include active items flagged `resurfaced`, so a tickled-back task/fragment reappears in the inbox even though it is not `kind='capture'`.

## Self-Check Results (run truthfully)

| Check | Command | Result |
|-------|---------|--------|
| Rust tests (tickler) | `cargo test tickler::` | PASS — 4/4 (soft_vs_hard_distinct, someday_tickled_back, sweep_resurfaces_due, sweep_deterministic) |
| Rust tests (full) | `cargo test` | PASS — 15 passed, 0 failed (11 prior + 4 new) |
| Clippy | `cargo clippy -- -D warnings` (via rustup toolchain) | PASS — clean |
| Frontend build/typecheck | `npm run build` (tsc && vite build) | PASS — 40 modules, dist built |
| No CREATE TABLE in 0002 | `grep -v '^--' 0002_tickler.sql \| grep -c 'CREATE TABLE'` | 0 |
| v_calendar + v_someday present | grep migration | both present |
| No soft/hard boolean | `grep -rni 'is_hard\|soft_or_hard\|hard_flag' src-tauri/src` | clean |
| No SQL in frontend lists | `grep -rni 'SELECT' src/lists/Someday.tsx src/lists/Calendar.tsx` | clean |
| No notification API in sweep | `grep -rni 'notification\|notify\|badge' .../tickler.rs` | only doc-comment text asserting "no notification" — no API used |
| resurface + apply present | grep tickler.rs | both non-empty |
| No DELETE FROM in tickler | grep tickler.rs | clean |
| D-09 triggers in lib.rs | `grep -ni 'sweep' src-tauri/src/lib.rs` | first-open call + timer call both present |

**Honest tooling note:** clippy was run via the rustup toolchain bin (`PATH="$HOME/.rustup/toolchains/stable-x86_64-apple-darwin/bin:$PATH" cargo clippy`) because a stray Homebrew `/usr/local/bin/cargo-clippy` (rustc 1.71.1) shadows it on PATH — the same environment issue flagged in 00-01, not a code issue.

**Acceptance grep nuance:** the `notification` grep matches two doc-comment lines that say "no notification" / "SILENTLY (no notification, D-07)". These are constraint assertions, not API usage — the sweep uses no notification/badge API. Documented rather than altered so the silence guarantee stays visible in the code.

The only checks not executed are the interactive `cargo tauri dev` GUI verification (requires a human at the window) — deferred to the end-of-phase human-verify gate per config (`human_verify_mode: end-of-phase`).

## Task Commits

1. **Task 1: Model defer_until + soft-tickler/hard-calendar distinction and views** — `cf79d7e` (feat)
2. **Task 2: Deterministic daily sweep — silent resurface, first-open + timer trigger** — `1865e1d` (feat)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 2 - Missing critical functionality] Redefined v_inbox so resurfaced items actually reach the inbox**
- **Found during:** Task 2
- **Issue:** The behavior spec requires resurfaced items to "appear in `v_inbox`", but the 0001 `v_inbox` filters `kind='capture'`. A resurfaced task/fragment (status flipped to active) would never appear there, so the D-07 "silently resurface into the inbox" requirement would be silently unmet.
- **Fix:** `0002_tickler.sql` drops and redefines `v_inbox` to surface active items that are either `kind='capture'` OR flagged `json_extract(payload,'$.resurfaced')=1`. The `sweep_resurfaces_due` test asserts the resurfaced item appears in `list_inbox()` and the calendar item does not.
- **Files modified:** `src-tauri/src/store/migrations/0002_tickler.sql`
- **Commit:** `1865e1d`

**2. [Rule 2 - Missing critical functionality] Resurface op now marks payload resurfaced=true (not just status)**
- **Found during:** Task 1
- **Issue:** The pre-existing `Change::Resurface` fold only flipped status to active; D-07 requires the item be flagged `resurfaced`. Without the flag the item is indistinguishable from a normal capture and cannot be surfaced/styled as resurfaced.
- **Fix:** Extended the `Resurface` fold in `oplog.rs` to read the current payload, set `resurfaced=true`, and write it back through the same per-field LWW path (so it stays idempotent and merge-safe).
- **Files modified:** `src-tauri/src/store/oplog.rs`
- **Commit:** `cf79d7e`

**3. [Decision, not a deviation] last_swept tracked in-memory instead of a SQL meta table**
- The plan says "track last-swept date." A SQL meta table would have added a `CREATE TABLE` to 0002, violating the Task 1 acceptance grep (`CREATE TABLE` count must be 0 — the D-08/DATA-05 no-new-base-table invariant). Tracked it in `AppState.last_swept: Mutex<Option<String>>` instead — sufficient local runtime bookkeeping, and the sweep is idempotent so a missed/duplicate run is harmless.

**Total deviations:** 2 auto-fixed (both Rule 2 correctness), plus one bookkeeping decision. No architectural changes, no scope creep. All edits to shared files (`lib.rs`, `harness/mod.rs`, `commands/mod.rs`) are additive and well-scoped to merge cleanly with the later Plan 00-02 capture-surface work.

## Known Stubs

None. The Someday/Calendar surfaces read live data via real commands (`list_someday`/`list_calendar`); the empty-state copy is intentional UX, not a stub. The components are not yet mounted in `App.tsx` (App still renders only QuickCapture + Inbox) — wiring them into the app shell is a Plan 00-02 / later UI concern, and the commands they call are registered and functional.

## Threat Flags

None. New surface (the sweep writer and the two view reads) is covered by the plan's threat register (T-00-11 tampering via the op-log-only writer — mitigated; T-00-12 parameterized view reads — mitigated). `deferred_due` uses a parameterized query with a fixed, code-owned kind allow-list (no user SQL).

## Next Phase Readiness

- Tickler is complete and proven deterministic on a fixed clock; Plan 00-04 (journal) and downstream phases build on the same op-log envelope with no schema rewrite.
- `cargo tauri dev` GUI smoke (defer an item, confirm it tickles back into the inbox flagged resurfaced; confirm Someday/Calendar render distinctly) is the remaining manual check, deferred to the end-of-phase human-verify gate.

## Self-Check: PASSED

All five created files exist on disk; both task commits (`cf79d7e`, `1865e1d`) are present in git history. Full Rust suite 15/15 green, clippy clean, frontend build clean. Working tree clean.
