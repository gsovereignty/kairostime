---
gsd_state_version: 1.0
milestone: v1.0
milestone_name: milestone
status: phase-complete
stopped_at: Completed 00-04-PLAN.md
last_updated: "2026-06-15T00:00:00Z"
last_activity: 2026-06-15 -- Completed Phase 00 Plan 04 (Journal + Dossier/Retention Substrate) — Phase 0 complete
progress:
  total_phases: 6
  completed_phases: 1
  total_plans: 4
  completed_plans: 4
  percent: 100
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-06-14)

**Core value:** The morning surface reliably produces 2-3 qualitatively different day-shapes, each with a truthful "why" (task -> project -> area -> stated values), and captures the one-sentence override that feeds tomorrow's answer.
**Current focus:** Phase 00 — deterministic-foundation

## Current Position

Phase: 00 (deterministic-foundation) — COMPLETE
Plan: 4 of 4
Status: Phase 00 complete (Plans 01, 02, 03, 04 all complete) — pending end-of-phase human-verify gate
Last activity: 2026-06-15 -- Completed Phase 00 Plan 04 (Journal + Dossier/Retention Substrate)

Progress: [██████████] 100%

## Performance Metrics

**Velocity:**

- Total plans completed: 4
- Average duration: ~24 min
- Total execution time: ~97 min

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 00 | 4 | ~97 min | ~24 min |

**Recent Trend:**

- Last 5 plans: 00-01 (~25 min, recovery close-out), 00-03 (~20 min, tickler), 00-02 (~22 min, capture surface), 00-04 (~30 min, journal substrate)
- Trend: —

*Updated after each plan completion*

## Accumulated Context

### Decisions

Decisions are logged in PROJECT.md Key Decisions table.
Recent decisions affecting current work:

- [Roadmap]: Forced dependency order — deterministic substrate before model, model boundary before model features, override-learning loop last (consumes surface output)
- [Roadmap]: Model harness split into its own phase (Phase 1) as a phase-gating component before any model-using feature
- [Roadmap]: GTD core (capture/tickler Phase 0 + clarify/organize Phase 2) ships fully offline-useful before the daily surface, as the day-one "carry" against emptiness churn
- [Roadmap]: CRDT-readiness (client UUIDs, soft-deletes, append-only op log) is a Phase 0 lock — wrong here means a rewrite; multi-device sync itself is NOT built this milestone
- [00-01]: Store connection uses rusqlite (bundled) + sqlite-vec for the loadable vector extension; sqlx 0.8 retained only as the tauri-plugin-sql floor (resolves Open-Question-1 / A3)
- [00-01]: sqlite-vec co-located in the same .db file (shape reserved, no vec0 query in Phase 0) — chosen over LanceDB for one-file portability; resolves the Phase 0 vector-store spike blocker
- [00-01]: Per-field LWW field_stamps registers make the single-actor fold commutative — the exact seam a real CRDT engine (Loro) replaces later with no schema rewrite
- [00-03]: Soft tickler defer vs hard calendar are DISTINCT concerns over the one items table (D-08) — distinction lives in kind ('calendar') + payload + which view renders, never a soft/hard boolean
- [00-03]: The tickler sweep is an op-log writer — emits one resurface op per due item (status→active + payload.resurfaced=true), never an in-place UPDATE/DELETE; deterministic + idempotent against the injectable Clock
- [00-03]: v_inbox redefined to surface resurfaced active items so swept tasks/fragments reappear in the inbox without being kind='capture' (D-07)
- [00-03]: last-swept date tracked in-memory in AppState (not a SQL meta table) to keep the D-08/DATA-05 no-new-base-table invariant; sweep idempotency makes a missed/duplicate run harmless
- [00-02]: whisper-rs + cpal are OPTIONAL behind a `whisper` cargo feature — the default build + all 16 tests are model-free and download nothing; the [ASSUMED] whisper-rs crate (Task 1 legitimacy gate, sandbox-denied lookup) is enabled only after the end-of-phase human-verify
- [00-02]: voice STT runs in-process behind a `Transcriber` trait; the WebView only triggers a command and never sees raw audio; the RAW transcript IS the immutable inbox item, written verbatim via the shared model-free capture_text (D-06), audio buffer dropped after transcription (no blob persisted)
- [00-02]: capture hotkey chord = CmdOrCtrl+Shift+Space; popup is a dedicated always-on-top `capture` WebviewWindow summoned with show→set_focus→set_always_on_top (tauri#9439); scoped capabilities/capture.json grants only core:default + global-shortcut:default (no SQL/FS, T-00-08)
- [00-04]: journal prompts are a DETERMINISTIC, model-free rotation — prompt_for_day(day_index) is a pure function over a fixed hand-authored set keyed off the injectable clock's day-index (D-10); no randomness, no model
- [00-04]: stated values vs observed behavior modeled as a DISTINCT Kind::Value + v_values view (D-12) — the gap is expressible in schema now with NO computation/belief-writing (dossier is a later phase); journal provenance (source_signal/observed_at) reuses the 0001-reserved columns, never re-added
- [00-04]: retain/evaporate is a WRITTEN policy (docs/retention-policy.md) guarded by a CI doc-existence check — Phase 0 documents the policy only, builds NO retention sweep; forgetting = tombstone + retention, not hard delete; voice keeps transcript only, never the audio blob (D-06)
- [00-04]: JournalPrompt uses an inline shadcn Card (not a Dialog primitive) — CLAUDE.md forbids new component primitives and none exists; an inline card is gentler than a modal (D-11)

### Pending Todos

None yet.

### Blockers/Concerns

- [Phase 0]: ~~sqlite-vec vs LanceDB day-one vector-store choice~~ RESOLVED in 00-01 — sqlite-vec co-located in the .db file (shape reserved, no queries yet)
- [Env]: Stray Homebrew `/usr/local/bin/cargo-clippy` (rustc 1.71.1) shadows the rustup clippy on PATH; `cargo clippy` must be run via the rustup toolchain bin until removed
- [Phase 1]: Research flag — GBNF authoring per verb, llama.cpp `response_format` bug workarounds, cross-hardware benchmark runner design warrant a planning spike
- [Phase 3]: Morning-surface mock (spec §9.1 "next artifact") is the highest-risk UX decision — treat as a design deliverable before coding the surface engine
- [Phase 4]: Research flag — trust-ramp calibration strategy and dossier contradiction-detection are MEDIUM-confidence; reserve a planning spike
- [Phase 5]: Research flag — anti-sycophancy prompt engineering for small instruct-tuned models and pattern-detection synthesis are MEDIUM-confidence; reserve a planning spike
- [Cross-cutting]: Capture must remain model-free in every phase — verify capture works with the model process killed at each phase exit

## Deferred Items

Items acknowledged and carried forward from previous milestone close:

| Category | Item | Status | Deferred At |
|----------|------|--------|-------------|
| *(none)* | | | |

## Session Continuity

Last session: 2026-06-15T00:00:00Z
Stopped at: Completed 00-04-PLAN.md (Journal + Dossier/Retention Substrate) — Phase 0 complete
Resume file: None

Pending end-of-phase human-verify (per config human_verify_mode=end-of-phase):
- 00-02 Task 1: whisper-rs package-legitimacy verification BEFORE enabling `--features whisper` (sandbox-denied crates.io lookup; checklist in 00-02-SUMMARY.md)
- 00-02 Task 4: live OS hotkey popup + live mic→STT verbatim verification (run `cargo tauri dev --features whisper`; checklist in 00-02-SUMMARY.md; add NSMicrophoneUsageDescription to Info.plist for the live run)
- 00-04: live journal GUI smoke (`cargo tauri dev`) — write an entry → see it re-read; the once-a-day prompt appears gently + dismisses (checklist in 00-04-SUMMARY.md)
- 00-04: hosted run of .github/workflows/docs-check.yml (shell logic verified locally, prints OK)
