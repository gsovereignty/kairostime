---
gsd_state_version: 1.0
milestone: v1.0
milestone_name: milestone
status: paused
stopped_at: Phase 1.1 planned — execution paused before start (see README.md)
last_updated: "2026-06-17T12:33:17.309Z"
last_activity: 2026-06-17 -- Paused before Phase 01.1 execution; README resume guide written
progress:
  total_phases: 7
  completed_phases: 2
  total_plans: 14
  completed_plans: 10
  percent: 29
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-06-14)

**Core value:** The morning surface reliably produces 2-3 qualitatively different day-shapes, each with a truthful "why" (task -> project -> area -> stated values), and captures the one-sentence override that feeds tomorrow's answer.
**Current focus:** Phase 01.1 — in-app-model-management-live-benchmarking

## Current Position

Phase: 01.1 (in-app-model-management-live-benchmarking) — PLANNED, PAUSED (not started)
Plan: 0 of 4 (all 4 plans written; no execution yet)
Status: Paused before Phase 01.1 execution — resume with `/gsd-execute-phase 1.1`
Last activity: 2026-06-17 -- Paused before Phase 01.1 execution; README resume guide written

Progress: [████▌░░░░░] 45%

## Performance Metrics

**Velocity:**

- Total plans completed: 15
- Average duration: ~16 min
- Total execution time: ~150 min

**By Phase:**

| Phase | Plans | Total | Avg/Plan |
|-------|-------|-------|----------|
| 00 | 4 | ~97 min | ~24 min |
| 01 | 5 | ~53 min | ~11 min |
| 1 | 6 | - | - |

**Recent Trend:**

- Last 5 plans: 01-01 (~11 min, LLM boundary), 01-02 (~13 min, parse verb slice), 01-03 (~5 min, embedding storage path), 01-05 (~10 min, graceful degradation), 01-04 (~14 min, eval gate + clarify/route + benchmark CLI)
- Trend: steady (model-free vertical slices)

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
- [01-01]: The one swappable LLM boundary is a single `LlmBackend` trait (parse/clarify_route/embed/available) + `LlmError`, mirroring harness/voice.rs Transcriber/VoiceError; backend identity is pure config data (BackendConfig), never a code branch (MODEL-01)
- [01-01]: EMBED_DIM=512 lives in llm/backend.rs as the single source of truth coupling the future migration 0004 vec0 DDL to the embed assert (D-09, Pitfall 4); never hard-coded elsewhere
- [01-01]: build_body sets EXACTLY ONE structured field per StructuredMode — grammar (Gbnf/llama.cpp) | response_format (JsonSchema/MLX) | neither (None); structurally impossible to set both (D-07 / llama.cpp #11988/#11847)
- [01-01]: LlmConfig holds separate generate vs embed BackendConfigs so embeddings can run on a different server/model than the chat verbs (RESEARCH Open Question 1); localhost-only, dummy api key, no remote path built (D-05)
- [01-01]: the COMPLETE llm/ module tree (incl. empty embed/availability/eval placeholders) is declared up front so Plans 02-05 fill bodies without re-editing any mod.rs (parallel-safe); harness imports zero llm code (Anti-Pattern 5 / T-01-03, grep-asserted)
- [01-01]: StubBackend is a plain `pub` struct (not #[cfg(test)]) so Plan 04's eval CLI uses it as a --stub dry-run; keeps the whole suite model-free (no network/download)
- [01-01]: async-openai 0.41 needs chat-completion+embedding features (pull in the _api-gated typed Client) alongside byot — byot alone does not expose Client/config (deviation from plan's `byot`-only feature spec)
- [01-02]: parse GBNF + JSON Schema constrain STRUCTURE only (kind enum, ISO-date-or-null defer_until, nullable project_id) — value accuracy (right day/link/classification) lives in the scorer, never the constraint (Pitfall 1 / D-13)
- [01-02]: validate_against_schema is the schema-PARAMETERIZED, reusable jsonschema backstop (D-07); decode_parse validates-BEFORE-deserialize so a schema-violating raw string is rejected as LlmError::SchemaValidation and never becomes a trusted ParseOut (T-01-04); Plan 04 reuses the helper for clarify_route
- [01-02]: defer_until is compared by chrono::NaiveDate CALENDAR DAY (not string) — same-day different-string scores correct, wrong day scores incorrect; this is what makes the gate measure VALUE not parse-rate (D-13 / T-01-05)
- [01-02]: parse.gold.jsonl + load_parse_gold fail LOUDLY on a malformed line (no silent skip), embedded via include_str! for CI determinism (mirrors migration embedding) — inspectable, model-free gold (D-12)
- [01-03]: migration 0004 materializes the vec0 shape Phase 0 reserved — vec_items(item_id TEXT PRIMARY KEY, embedding FLOAT[512]); the FLOAT[512] literal is coupled-by-comment to the Rust EMBED_DIM constant (D-09 / Pitfall 4 / T-01-07), so the dim lives in one place and the DDL + embed verb assert + insert-helper assert all key off it
- [01-03]: the embed verb truncates an OVERSIZED vector to the leading EMBED_DIM dims (Matryoshka consistent-truncation rule — servers ignoring the dimensions param return native width, e.g. EmbeddingGemma-308M = 768) and errors LOUDLY on an UNDERSIZED vector; the same truncation rule MUST be applied at query time in Phase 2 semantic search
- [01-03]: the embedding is DERIVED-ONLY — vec_items is a separate table keyed by item_id; the one-shot backfill READS the immutable captures and writes ONLY there, emitting NO op and never mutating a source item (D-10 / DATA-01 / CAP-03 / T-01-08, test-asserted op_log + payloads byte-identical)
- [01-03]: vec0 honours neither UPSERT nor INSERT OR REPLACE on the PK — insert_embedding uses explicit delete-then-insert for upsert semantics on item_id (idempotent backfill re-run); sqlite-vec auto-extension must be registered BEFORE Connection::open (the hook fires at open, not retroactively)
- [01-05]: graceful degradation = a pure transition(last,new) returning Some(ModelReturned) ONLY on Unreachable→Reachable; the actual app_handle.emit stays in the lib.rs timer so availability.rs is unit-testable via a test-double sink (no live Tauri/network); no busy poll (D-17, MODEL-05, T-01-13)
- [01-05]: the availability probe runs in a low-frequency guarded timer mirroring the tickler interval and NEVER on the capture hot path; the standing exit check is codified as capture_path_has_no_llm_dependency (capture imports nothing from the model boundary, CAP-04 / T-01-14)
- [01-05]: the UI-readable availability_status command returns a bool (reachable), reading the managed AvailabilityState flag (not a constant) — backend.rs untouched (no Serialize added); ModelFreeIndicator is a quiet shadcn-Card-only feature component (renders nothing while reachable), authoring no new src/components/ui/ primitive (D-15/D-16/D-20)
- [01-04]: clarify_route mirrors parse end-to-end (structure-only GBNF + mirrored schema, classification enum + targets array; decode_route validates-BEFORE-deserialize) and REUSES Plan 02's schema-parameterized validate_against_schema verbatim — schema-violating route output is rejected, never a trusted RouteOut (D-06/D-07/T-01-10)
- [01-04]: the adoption gate is PURE logic — gate(candidate, incumbent, floors) Adopts ONLY when, for EVERY verb, candidate >= floor AND candidate >= incumbent; any below-floor OR regression rejects (one reason per failing verb). Per-verb floor AND no-regression is the D-14/MODEL-04 discipline (T-01-12)
- [01-04]: per-verb floors are a code-owned PLACEHOLDER_FLOORS constant marked baseline-set-in-Plan-06 (Open Question 3 — floors derived from a MEASURED incumbent run, never guessed); the no-regression half bites now, the absolute floor is calibrated live in Plan 06
- [01-04]: score_route measures VALUE not parse-rate — classification by enum normalization (reusing the parse scorer's case/space helper), targets by order-independent SET match (the route analog of parse's calendar-day date equality)
- [01-04]: the Report carries hardware as a first-class row column with peak_memory_mb + time_to_first_token_ms (Pitfall 6) so the cross-hardware comparison is schema-native even with one machine populated; Deserialize added (unlike views.rs UI-only rows) because the artifact round-trips JSON/JSONL (D-19)
- [01-04]: the eval/benchmark CLI is a SEPARATE bin (src/bin/eval.rs), NOT a Tauri command (never in invoke_handler, D-18/T-01-11); times with std::time::Instant not literal criterion (A1); --stub is a fully-offline model-free dry run, the LIVE model run is the Plan 06 human-verify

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

Last session: 2026-06-17
Stopped at: Paused before Phase 01.1 execution — see README.md for the full resume guide (checkpoint-dense phase; pending execution-mode decision)
Resume file: .planning/phases/01.1-in-app-model-management-live-benchmarking/01.1-CONTEXT.md

Pending end-of-phase human-verify (per config human_verify_mode=end-of-phase):

- ~~01-01: package-legitimacy verification of async-openai / jsonschema / async-trait / clap (all [ASSUMED])~~ RESOLVED 2026-06-16 in 01-06 — all four verified legitimate (clean cargo tree, canonical repos, healthy downloads); llama-server b9664 pinned + checksummed. See 01-06-PROVENANCE.md.
- 00-02 Task 1: whisper-rs package-legitimacy verification BEFORE enabling `--features whisper` (sandbox-denied crates.io lookup; checklist in 00-02-SUMMARY.md)
- 00-02 Task 4: live OS hotkey popup + live mic→STT verbatim verification (run `cargo tauri dev --features whisper`; checklist in 00-02-SUMMARY.md; add NSMicrophoneUsageDescription to Info.plist for the live run)
- 00-04: live journal GUI smoke (`cargo tauri dev`) — write an entry → see it re-read; the once-a-day prompt appears gently + dismisses (checklist in 00-04-SUMMARY.md)
- 00-04: hosted run of .github/workflows/docs-check.yml (shell logic verified locally, prints OK)
