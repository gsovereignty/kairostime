---
phase: 00-deterministic-foundation
plan: 04
subsystem: journal
tags: [rust, tauri2, sqlite, op-log, lww, journal, provenance, retention, dossier, deterministic, fixed-clock, react, shadcn, ci]

# Dependency graph
requires:
  - "00-01 — CRDT-ready store (items, op log, LWW reducer, v_journal stub, injectable Clock, reserved provenance columns observed_at/source_signal/supersedes)"
  - "00-03 — view-redefinition (DROP+CREATE) migration pattern + set_field op-log path"
provides:
  - "Silent journal: write_entry stores a verbatim, re-readable kind='journal' artifact (REFL-02) with provenance (source_signal='journal' + observed_at, DATA-06) via the op log"
  - "Deterministic, model-free prompt rotation (D-10): prompt_for_day(day_index) is a pure function over a fixed hand-authored PROMPTS set; todays_prompt(clock) keyed off the injectable clock's day-index"
  - "v_journal redefined to the canonical view pattern; v_values added — stated values (kind='value') vs observed behavior expressible as a D-12 schema foundation (no machinery)"
  - "Kind::Value variant; JournalRow + Store::list_journal read; commands write_journal_entry / list_journal / todays_journal_prompt (UI↔journal seam)"
  - "Dumb shadcn Journal.tsx (textarea compose + card re-read) + JournalPrompt.tsx (gentle dismissible once-a-day prompt) — existing components only"
  - "docs/retention-policy.md — written retain/evaporate design artifact (DATA-07, D-12)"
  - ".github/workflows/docs-check.yml — CI doc-existence gate for the retention policy"
affects: [all-downstream-phases, phase-4-dossier]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "journal-write-as-op-log: write_entry emits one create_item{kind:journal} then stamps provenance via set_field ops (source_signal/observed_at) — no in-place mutation, no model, no belief-writing"
    - "deterministic prompt rotation: pure day_index mod PROMPTS.len() (rem_euclid for pre-epoch test clocks) — no randomness, no model, reproducible under FixedClock"
    - "stated-values vs observed-behavior as a DISTINCT kind ('value') + its own view (v_values), making the D-12 gap expressible with zero computation"
    - "provenance reused, never duplicated: 0003 sets the 0001-reserved columns through the op log rather than re-adding them"

key-files:
  created:
    - "src-tauri/src/store/migrations/0003_journal_substrate.sql — redefine v_journal (canonical pattern) + add v_values (D-12 stated-values surface); no new base table, no column re-add"
    - "src-tauri/src/harness/journal.rs — PROMPTS set + deterministic rotation (prompt_for_day/day_index/todays_prompt) + write_entry with provenance; 3 named test modules"
    - "src-tauri/src/store/provenance_present.rs — store::provenance_present test (provenance columns populated, not null)"
    - "src-tauri/src/commands/journal.rs — write_journal_entry / list_journal / todays_journal_prompt commands"
    - "src/journal/Journal.tsx — shadcn compose (textarea) + card-based re-read list"
    - "src/journal/JournalPrompt.tsx — gentle, dismissible once-a-day prompt (Card+Button, localStorage day-guard)"
    - "docs/retention-policy.md — retain/evaporate policy design artifact (DATA-07)"
    - ".github/workflows/docs-check.yml — non-watch CI doc-existence gate"
  modified:
    - "src-tauri/src/store/mod.rs — apply MIGRATION_0003; register provenance_present test module"
    - "src-tauri/src/store/item.rs — add Kind::Value"
    - "src-tauri/src/store/views.rs — JournalRow + list_journal read over v_journal"
    - "src-tauri/src/harness/mod.rs — register journal module (additive)"
    - "src-tauri/src/commands/mod.rs — register journal module (additive)"
    - "src-tauri/src/lib.rs — register 3 journal commands (additive; capture/tickler/voice preserved)"
    - "src/App.tsx — mount <Journal /> in the app shell"

key-decisions:
  - "JournalPrompt built from existing shadcn Card+Button (an inline dashed card), NOT a new Dialog/Alert primitive — CLAUDE.md forbids authoring new component primitives and no Dialog primitive exists. A quiet inline card is also gentler than a modal nag (D-11). [CLAUDE.md-driven, Rule 3]"
  - "Once-a-day gating uses a localStorage dismissed-day key in the WebView (gentle UI bookkeeping), not a synced item — consistent with the 00-03 'runtime bookkeeping is not item data' decision"
  - "provenance stamped via two set_field ops after the create (source_signal already in the op-log allow-list) — reuses the 0001-reserved columns with zero schema re-add"
  - "values-vs-behavior modeled as Kind::Value + v_values view; foundation only — nothing computes or reconciles the gap this phase (D-12)"
  - "v_journal redefined (DROP+CREATE) to the canonical status-tombstone-aware pattern so the journal read surface lives with the journal substrate"

requirements-completed: [REFL-02, DATA-06, DATA-07]

# Metrics
duration: ~30min
completed: 2026-06-15
---

# Phase 0 Plan 04: Journal + Dossier/Retention Substrate Summary

**A silent, always-open daily journal over the Plan 01 op-log store: each entry is a plain, verbatim, re-readable artifact (`kind='journal'`) carrying provenance (`source_signal='journal'` + `observed_at`, DATA-06); a gentle, dismissible once-a-day prompt is drawn from a small hand-authored set by a deterministic, model-free rotation keyed off the injectable clock's day-index (D-10/D-11); the expensive-to-retrofit stated-values-vs-observed-behavior separation is laid as a distinct `kind='value'` + `v_values` view (D-12); and the retain/evaporate stance is a written, CI-guarded design artifact (DATA-07) — schema + documented policy + UI only, with no model, no belief-writing, and no retention sweep.**

## Performance

- **Duration:** ~30 min
- **Completed:** 2026-06-15
- **Tasks:** 2 (Task 1 TDD; Task 2 docs+CI)
- **Files:** 8 created, 7 modified

## Accomplishments

- **Silent re-readable journal (REFL-02):** `harness::journal::write_entry` emits ONE `create_item{kind:journal}` op with the verbatim (clamped) text, then stamps provenance through the op log. Re-reading via `v_journal`/`list_journal` returns the entry verbatim. The journal is always available to write; quietness is the feature.
- **Provenance is present (DATA-06):** every entry row carries `source_signal='journal'` and a populated `observed_at` timestamp — reusing the columns 0001 reserved, never re-adding them. Proven by `store::provenance_present`.
- **Deterministic, model-free prompts (D-10/D-11):** `prompt_for_day(day_index)` is a pure rotation over a fixed hand-authored `PROMPTS` set; `todays_prompt(clock)` is keyed off the injectable clock's day-index. Same day-index ⇒ same prompt; one period surfaces every prompt exactly once; no randomness, no model.
- **Values-vs-behavior expressible (D-12):** `Kind::Value` + a `v_values` view make the stated-values vs observed-behavior gap structurally representable now, so the later dossier can compare "what you said matters" against "what you did" with no schema rewrite. No computation fills the gap this phase.
- **Retain/evaporate policy written (DATA-07):** `docs/retention-policy.md` states the curated-absorption-over-total-capture stance, a per-kind retain/evaporate table, the explicit no-audio-blob rule (D-06), forgetting as tombstone + retention (not hard delete), and confirms Phase 0 documents the policy only — no sweep is built.
- **CI doc gate (Wave 0 gap):** `.github/workflows/docs-check.yml` fails if the retention policy is missing/empty or omits the retain + no-audio rules. Non-watch shell check.
- **Additive registrations:** the journal module/commands were added alongside the existing capture/tickler/voice registrations in `lib.rs`, `harness/mod.rs`, `commands/mod.rs` — none clobbered (6 prior command registrations preserved).

## Self-Check Results (run truthfully)

| Check | Command | Result |
|-------|---------|--------|
| Rust build | `cargo build` (src-tauri) | PASS |
| Named tests | `cargo test -- journal::entry_rereadable journal::prompt_rotation_deterministic store::provenance_present` | PASS — 5 matched, 0 failed |
| Rust tests (full) | `cargo test` | PASS — 22 passed, 0 failed (16 prior + 6 new) |
| Clippy | `cargo clippy -- -D warnings` (via rustup toolchain) | PASS — clean |
| Frontend build/typecheck | `npm run build` (tsc && vite build) | PASS — 49 modules, dist built |
| Model-free prompts | `grep -rniE 'rand\|random\|llm\|openai\|model' harness/journal.rs` | only doc-comment "no randomness/model" assertions — no API |
| No observed_at re-add in 0003 | `grep -ci 'add column' 0003_journal_substrate.sql` | 0 (provenance reused) |
| Value kind in migration | `grep -ci "kind = 'value'" 0003_journal_substrate.sql` | 1 (expressible) |
| No retention machinery in src | `grep -rniE 'evaporate\|retention_sweep\|prune\|forget' src-tauri/src` | only one doc-comment line pointing AT the policy doc — no code |
| No SQL in journal frontend | `grep -rniE 'SELECT\|INSERT\|...' src/journal/` | clean |
| Journal invokes commands | grep `invoke(...journal...)` src/journal | present (list_journal / write_journal_entry / todays_journal_prompt) |
| shadcn-only imports | grep `components/ui` src/journal | only Button / Card / Textarea (no new primitives) |
| Task 2 verify | `test -s docs/... && grep retain && grep audio` / `test -f docs-check.yml` | OK / CI-OK |

**Honest tooling note:** clippy was run via the rustup toolchain bin (`PATH="$HOME/.rustup/toolchains/stable-x86_64-apple-darwin/bin:$PATH" cargo clippy`) because a stray Homebrew `/usr/local/bin/cargo-clippy` (rustc 1.71.1) shadows it on PATH — the same environment issue flagged in 00-01/00-03, not a code issue.

**Test-filter nuance (honest):** `cargo test` accepts only one positional filter, so the plan's three-filter command must be run as `cargo test -- <f1> <f2> <f3>` (filters passed to the test binary). Run that way it selects 5 tests (the named groups plus their sibling cases) — all green.

The only checks not executed are the interactive `cargo tauri dev` GUI verification (typing a journal entry and seeing it re-read; the once-a-day prompt appearing gently and dismissing) and the GitHub-hosted CI run of `docs-check.yml` — both deferred to the end-of-phase human-verify gate per config (`human_verify_mode: end-of-phase`). The CI job's shell logic was verified locally and prints `OK`.

## Task Commits

1. **Task 1: silent journal + provenance & values/behavior schema substrate** — `5b81233` (feat)
2. **Task 2: retain/evaporate retention policy + CI doc-existence check** — `a1925be` (docs)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking / CLAUDE.md-driven] JournalPrompt uses an inline shadcn Card, not a new Dialog/Alert primitive**
- **Found during:** Task 1 (building `JournalPrompt.tsx`)
- **Issue:** The plan suggests "a dismissible shadcn dialog/alert". No Dialog or Alert primitive exists in `src/components/ui/` (only button, card, input, textarea), and CLAUDE.md (both global and project) hard-forbids authoring new component primitives. Adding a Dialog primitive would violate CLAUDE.md, which takes precedence over plan instructions.
- **Fix:** Built `JournalPrompt` from the existing `Card` + `Button` as a quiet, inline, dismissible dashed card with "Reflect" / "Not now" actions, gated to at most once a day via a `localStorage` dismissed-day key. This is also more faithful to D-11 ("gentle, never nagging") than a modal dialog would be.
- **Files modified:** `src/journal/JournalPrompt.tsx`
- **Commit:** `5b81233`

### Decisions (not deviations)

- **v_journal redefined (DROP+CREATE).** 0001 already declared `v_journal`; 0003 redefines it to the canonical status-tombstone-aware pattern (matching the 00-03 tickler-migration convention) so the journal read surface lives with the journal substrate. Behavior is equivalent (kind='journal', non-deleted, newest first).
- **Provenance via two set_field ops after the create.** `source_signal` and `observed_at` are already in the op-log `set_field` allow-list, so the entry's provenance is stamped through the same append-only path — no new write mechanism, no column re-add.

**Total deviations:** 1 auto-fixed (Rule 3, CLAUDE.md-driven UI primitive choice). No architectural changes, no scope creep. All shared-file edits are additive; the existing capture/tickler/voice command registrations are preserved.

## Known Stubs

None. The Journal surface reads/writes live data through real commands (`list_journal` / `write_journal_entry` / `todays_journal_prompt`); empty-state copy is intentional UX, not a stub. `v_values` and `Kind::Value` are an intentional, documented D-12 **schema foundation** — the plan explicitly scopes this to "schema + policy ONLY, no machinery", so the absence of values-writing/reconciliation code is by design (the dossier engine is a later phase), not an unfinished stub.

## Threat Flags

None beyond the plan's threat register. New surface is covered:
- **T-00-14 (Tampering):** journal text is written via the parameterized `create_item`/`set_field` op path; no SQL string-concat; no SQL exposed to the WebView (mitigated).
- **T-00-16 (Repudiation):** every entry carries `source_signal` + `observed_at` and is appended to the op log — corrections traceable (mitigated).
- **T-00-15 (Information Disclosure):** full journal text is not logged at info level; at-rest encryption deferred and flagged to the user in `docs/retention-policy.md` (accepted this phase, per plan).

## Next Phase Readiness

- The journal is the only real corpus Phase 0 produces, and it is now live: re-readable, provenance-bearing entries on the op-log envelope; deterministic gentle prompts; the values-vs-behavior schema foundation in place for the Phase 4 dossier with no rewrite.
- Remaining manual checks (deferred to the end-of-phase human-verify gate): `cargo tauri dev` GUI smoke (write an entry → see it re-read; the once-a-day prompt appears gently and dismisses) and a hosted run of `docs-check.yml`.

## Self-Check: PASSED

All 8 created files exist on disk; both task commits (`5b81233`, `a1925be`) are present in git history. Full Rust suite 22/22 green, clippy clean, frontend build clean (49 modules). The 6 existing capture/tickler/voice command registrations are preserved (additive). Working tree clean apart from gitignored build output.
