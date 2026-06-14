# Walking Skeleton — Kairostime

**Phase:** 0 (Deterministic Foundation)
**Generated:** 2026-06-14

## Capability Proven End-to-End

A user types a thought into a shadcn quick-text box; it is written through the append-only `(actor, counter)` op log, folded by a single-actor LWW reducer into the materialized `items` table, and read back through the `v_inbox` SQL view into a shadcn inbox list — all on-device, model-free, with no schema that would force a rewrite when sync arrives.

## Architectural Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Backend / harness language | Rust + Tauri 2 | D-01 locked. One deterministic language owns the loop/persistence; sovereign, ~12MB bundle; same harness extends to deferred mobile without a rewrite. |
| Data layer | SQLite via `sqlx` (0.8 floor) | D-01. Single-file, embeddable, transactional, inspectable, portable (no lock-in). |
| Write path | Append-only op log → materialized-view reducer (NOT in-place row mutation) | D-01 + ARCHITECTURE Pattern 3. The merge-ready envelope — the highest-leverage "get it right once" decision (Pitfall 2). |
| IDs | Client-generated UUIDv7 (`uuid` v7 feature) | DATA-02. Time-ordered, globally unique, sync-safe; never autoincrement. |
| Deletes | Soft tombstones only (`status='deleted'`) | DATA-03. No `DELETE FROM items` anywhere — preserves causal identity to merge. |
| GTD lists | SQL VIEWS over the one `items` table | DATA-05. `v_inbox`, `v_someday`, `v_calendar`, `v_journal` — never separate base tables. |
| Vector store | sqlite-vec, co-located in the same `.db` file (shape reserved, no queries) | D-03. One file = one backup = one inspectable artifact; Phase 2 search becomes additive. |
| Frontend | React + shadcn/ui (dumb surfaces) | D-02 + global rule. Reuse existing shadcn components only — author no new primitives. |
| UI ↔ store seam | Tauri commands only; WebView never touches SQL | ARCHITECTURE "UI is dumb"; V4 capability scoping. |
| Clock | Injectable `Clock` trait (`SystemClock` + `FixedClock`) | Deterministic tickler/journal tests (Wave 0). |
| Directory layout | `src-tauri/{store/, harness/, commands/}` + `src/{capture/, lists/, journal/}` + `docs/` | ARCHITECTURE: physical `store/` vs `harness/` separation; `llm/` is Phase 1. |

## Stack Touched in Phase 1 (Walking Skeleton = Plan 01)

- [x] Project scaffold (Tauri 2 + React-TS + shadcn, `cargo build`/`cargo test` runner, clippy)
- [x] Routing — main window + (Plan 02) dedicated `capture` popup window
- [x] Database — real write (op-log `create_item`) AND real read (`v_inbox` view)
- [x] UI — shadcn quick-text box wired to `capture_text`; shadcn inbox list reading `list_inbox`
- [x] Local full-stack run command — `cargo tauri dev` exercises capture → inbox end-to-end

## Out of Scope (Deferred to Later Slices / Phases)

- Any LLM/model use, clarify, auto-filing, semantic search (Phase 1–2)
- The morning surface (Phase 3), the learning engine (Phase 4), dossier synthesis (Phase 5)
- Multi-device sync + a real CRDT engine (Loro) — Phase 0 keeps the merge-ready envelope only
- Active retention/evaporation sweep + belief-writing machinery (Phase 0 = schema + policy only)
- Audio-blob storage for voice (transcript is the immutable capture, D-06)
- Notification/OS-badge nudge on tickler resurface (Phase 0 = silent inbox insert)

## Subsequent Slice Plan (this phase, on top of the skeleton)

- **Plan 02 — Capture frontends:** global-hotkey always-on-top popup (D-05) + on-device voice → verbatim immutable transcript (D-06). No envelope changes.
- **Plan 03 — Tickler:** `defer_until`, deterministic silent sweep (D-07/09), soft tickler vs hard calendar distinct (D-08), Someday tickled back. Views only, over the one store.
- **Plan 04 — Journal + substrate seed:** rotating gentle prompts (D-10/11), re-readable entries (REFL-02), provenance + values-vs-behavior schema foundations (D-12), `docs/retention-policy.md` (DATA-07). Schema + policy only, no machinery.

**Contract:** Every later slice (this phase and all downstream phases) MUST honor the merge-ready envelope above — client UUIDs, tombstone-only deletes, op-log-as-write-path, lists-as-views. This is non-negotiable; violating it is the rewrite the project exists to avoid.
