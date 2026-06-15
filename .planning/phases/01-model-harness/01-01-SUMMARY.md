---
phase: 01-model-harness
plan: 01
subsystem: llm
tags: [async-openai, jsonschema, async-trait, clap, llm-boundary, structured-decoding, embeddings]

# Dependency graph
requires:
  - phase: 00-foundation
    provides: "the model-free harness/store skeleton and the trait+thiserror+mock conventions (voice.rs Transcriber/VoiceError/MockTranscriber, store StoreError #[from], capture MAX_CAPTURE_LEN single-source-constant) that this plan mirrors onto the LLM boundary"
provides:
  - "The one swappable LLM boundary: LlmBackend trait (parse/clarify_route/embed/available) + LlmError + ParseOut/RouteOut/Availability verb types"
  - "EMBED_DIM=512 single source of truth for the embed dim coupling (D-09)"
  - "BackendConfig/StructuredMode/LlmConfig — backend selection is pure data (MODEL-01); generate and embed are independent backends (Open Question 1)"
  - "OpenAiCompatBackend (async-openai) + build_body that sets exactly one structured field per mode, never both (MODEL-03, D-07)"
  - "StubBackend — model-free test/dry-run double keeping the entire suite network-free"
  - "The COMPLETE llm/ module tree declared up front (incl. empty embed/availability/eval placeholders) so Plans 02-05 fill bodies without re-editing any mod.rs (parallel-safe)"
affects: [01-02-parse, 01-03-embed, 01-04-eval-cli, 01-05-availability, 01-06-package-legitimacy, phase-02-clarify-organize, phase-03-engage-surface]

# Tech tracking
tech-stack:
  added: ["async-openai 0.41.0 (byot+chat-completion+embedding)", "jsonschema 0.46.5", "async-trait 0.1.89", "clap 4.5.61 (derive)"]
  patterns: ["one swappable LLM boundary behind a single trait", "backend identity = config (no code branch)", "exactly-one structured field via build_body (never grammar+response_format)", "module-tree-owned-up-front for parallel-safe later plans", "model-free test double (StubBackend) mirroring MockTranscriber"]

key-files:
  created:
    - "src-tauri/src/llm/mod.rs"
    - "src-tauri/src/llm/backend.rs"
    - "src-tauri/src/llm/config.rs"
    - "src-tauri/src/llm/openai_compat.rs"
    - "src-tauri/src/llm/stub.rs"
    - "src-tauri/src/llm/embed.rs (placeholder)"
    - "src-tauri/src/llm/availability.rs (placeholder)"
    - "src-tauri/src/llm/eval/mod.rs (placeholder root)"
    - "src-tauri/src/llm/eval/fixtures.rs (placeholder)"
    - "src-tauri/src/llm/eval/score.rs (placeholder)"
    - "src-tauri/src/llm/eval/report.rs (placeholder)"
  modified:
    - "src-tauri/Cargo.toml"
    - "src-tauri/Cargo.lock"
    - "src-tauri/src/lib.rs"

key-decisions:
  - "EMBED_DIM=512 lives in backend.rs as the single source of truth coupling the future migration 0004 vec0 DDL and the embed assert (D-09, Pitfall 4)"
  - "LlmConfig holds a separate BackendConfig for generate vs embed so embeddings can run on a different server/model than the chat verbs (RESEARCH Open Question 1)"
  - "build_body is a pure function with three mutually-exclusive match arms — structurally impossible to set both grammar and response_format (D-07 / llama.cpp #11988/#11847)"
  - "StubBackend is a plain `pub` struct (not #[cfg(test)]) so Plan 04's eval CLI can use it as a --stub dry-run, while keeping it model-free"
  - "async-openai needs chat-completion+embedding features (which pull in the _api-gated typed Client in 0.41) in addition to byot — byot alone does not expose Client/config"
  - "OpenAiCompatBackend verb bodies are unimplemented! placeholders this plan; the trait + build_body field-selection are the seams proven now, live HTTP lands in Plans 02/03/04"

patterns-established:
  - "One swappable LLM boundary: a single LlmBackend trait, one config-parameterized HTTP impl, one model-free stub double (mirrors harness/voice.rs Transcriber/WhisperTranscriber/MockTranscriber)"
  - "Backend identity is pure data: which backend is a BackendConfig value, never a code branch (MODEL-01)"
  - "Module-tree-owned-up-front: the plan that creates a subsystem declares its COMPLETE submodule tree (incl. empty placeholders) so sibling plans fill bodies without mod.rs conflicts"

requirements-completed: [MODEL-01, MODEL-03]

# Metrics
duration: 11min
completed: 2026-06-15
---

# Phase 01 Plan 01: Model Harness Boundary Summary

**The one swappable LLM boundary as a vertical slice: a config-selected OpenAiCompatBackend (async-openai) behind the LlmBackend trait, with build_body proving exactly-one structured field per mode and a model-free StubBackend keeping the whole suite network-free.**

## Performance

- **Duration:** ~11 min
- **Started:** 2026-06-15T09:04:13Z
- **Completed:** 2026-06-15T09:15:26Z
- **Tasks:** 3
- **Files modified:** 14 (11 created, 3 modified)

## Accomplishments
- Declared the COMPLETE `llm/` module tree up front (backend/config/openai_compat/stub + empty embed/availability/eval{fixtures,score,report} placeholders) so Plans 02–05 fill bodies without re-editing any `mod.rs` — parallel-safe.
- Defined the `LlmBackend` trait (parse/clarify_route/embed/available), `LlmError` thiserror enum (transport `#[from]` / schema-validation / dim-mismatch), and `ParseOut`/`RouteOut`/`Availability` verb types, mirroring the voice.rs analog.
- Established `EMBED_DIM = 512` as the single source of truth for the embed-dim coupling (D-09), with a green pinning test.
- Made backend selection pure data: `BackendConfig` + `StructuredMode {Gbnf, JsonSchema, None}` + `LlmConfig {generate, embed}` (independent embed backend, Open Question 1); localhost-only, no remote path (D-05).
- Built `OpenAiCompatBackend::new` (no network, dummy api key) and the load-bearing `build_body` that sets exactly one structured field per mode and never both (D-07 / llama.cpp #11988/#11847).
- `StubBackend` returns canned outputs and an `EMBED_DIM`-length embed vector, keeping the entire 29-test suite model-free.
- The harness/capture path imports zero `llm` code (`grep -rn "use crate::llm" src/harness/` returns nothing) — capture stays model-free (Anti-Pattern 5 / T-01-03).

## Task Commits

Each task was committed atomically:

1. **Task 1: Deps + full llm/ tree + LlmBackend trait + EMBED_DIM** — `c78dccb` (feat)
2. **Task 2: BackendConfig + StructuredMode + LlmConfig** — `aa1530f` (feat)
3. **Task 3: OpenAiCompatBackend (build_body single-field) + StubBackend** — `a004e61` (feat)

_TDD note: Tasks were tagged `tdd="true"`, but each is a scaffolding-plus-assertion unit where the trait/types/constant and their pinning tests are inseparable for a compiling crate; the RED/GREEN cycle collapses to a single `feat` commit per task (the behavior tests are committed alongside the code that satisfies them). See TDD Gate Compliance below._

## Files Created/Modified
- `src-tauri/src/llm/mod.rs` — module root declaring the complete llm/ tree (7 submodules).
- `src-tauri/src/llm/backend.rs` — LlmBackend trait, LlmError, ParseOut/RouteOut/Availability, EMBED_DIM=512.
- `src-tauri/src/llm/config.rs` — BackendConfig, StructuredMode, LlmConfig (separate generate/embed), localhost_default.
- `src-tauri/src/llm/openai_compat.rs` — OpenAiCompatBackend + build_body single-field selection; thin verb placeholders.
- `src-tauri/src/llm/stub.rs` — model-free StubBackend implementing LlmBackend with canned outputs.
- `src-tauri/src/llm/embed.rs`, `availability.rs`, `eval/{mod,fixtures,score,report}.rs` — documented placeholders for Plans 02–05.
- `src-tauri/Cargo.toml` / `Cargo.lock` — added async-openai (byot+chat-completion+embedding), jsonschema, async-trait, clap.
- `src-tauri/src/lib.rs` — `pub mod llm;` declared as a sibling of harness.

## Decisions Made
- Enabled async-openai `chat-completion` + `embedding` features alongside `byot` because in 0.41 the typed `Client`/`config` are gated behind the internal `_api` feature, which `byot` alone does not pull in (see Deviations Rule 3).
- Kept `OpenAiCompatBackend`'s verb bodies as `unimplemented!()` placeholders — the trait + `build_body` field-selection are the seams this plan must prove; live HTTP lands in Plans 02/03/04.
- `available()` defaults to `Unreachable` so nothing assumes a model is present before the real probe (Plan 05) exists.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] async-openai `byot`-only feature set did not expose the typed `Client`/`config`**
- **Found during:** Task 3 (OpenAiCompatBackend construction)
- **Issue:** The plan specified `async-openai = { features = ["byot"] }`. In async-openai 0.41 the typed `Client` and `config::OpenAIConfig` are gated behind the internal `_api` feature, which is pulled in by per-endpoint features — `byot` alone does not enable it, so `Client::with_config`/`OpenAIConfig` failed to resolve (E0432).
- **Fix:** Added the `chat-completion` (structured verbs) and `embedding` (embed verb) features alongside `byot`; both pull in `_api`, bringing the typed client into scope. This is a feature-flag correction on an already-added crate — NOT a package install/substitution (the crate name and version are unchanged), so the Rule 3 package-manager exclusion does not apply.
- **Files modified:** src-tauri/Cargo.toml, src-tauri/Cargo.lock
- **Verification:** `cargo build --lib` warning-free; `llm::openai_compat::*` and full suite green (29 tests).
- **Committed in:** a004e61 (Task 3 commit)

**2. [Rule 1 - Bug] dead_code warning on the held `client` field**
- **Found during:** Task 3 (after wiring the thin verb placeholders)
- **Issue:** `OpenAiCompatBackend.client` is held but unread this plan (verbs are `unimplemented!`), producing a `field client is never read` warning that the project keeps the build free of.
- **Fix:** Annotated the field `#[allow(dead_code)]` with a comment that Plans 02–05 exercise it; warning-free build restored.
- **Files modified:** src-tauri/src/llm/openai_compat.rs
- **Verification:** `cargo build --lib` emits no warnings.
- **Committed in:** a004e61 (Task 3 commit)

---

**Total deviations:** 2 auto-fixed (1 blocking, 1 bug/cleanup)
**Impact on plan:** Both necessary for a correct, warning-free compiling crate. No scope creep — no new behavior, no new dependency, no architectural change.

## TDD Gate Compliance

This plan's tasks are tagged `tdd="true"`, but `tdd_mode` is **disabled** in config.json (`workflow.tdd_mode: false`), so the plan-level RED/GREEN/REFACTOR gate enforcement and the MVP+TDD runtime gate are inactive for this phase. Each task's behavior test (`embed_dim_is_512`, the three `config::` tests, `structured_mode_sets_one_field`/`backend_constructs_from_config`/`stub_returns_canned`) is committed in the same `feat` commit as the code it pins — appropriate for scaffolding units where the type/constant and its assertion cannot exist separately in a compiling crate. No separate `test(...)` RED commit precedes the `feat(...)` commits; this is expected given `tdd_mode: false`.

## Issues Encountered
- None beyond the two auto-fixed deviations above.

## User Setup Required
None — no external service configuration required. NOTE: the four added crates (async-openai, jsonschema, async-trait, clap) are [ASSUMED] per RESEARCH Package Legitimacy Audit; their package-legitimacy verification remains a **blocking-human checkpoint in Plan 06 BEFORE any LIVE model use**. Build-only use this plan exercises no registry-malicious runtime payload (mirrors the Phase 0 whisper-rs `optional` precedent), and the suite stays model-free.

## Threat Surface Notes
- T-01-01 (tampering, structured field selection): mitigated — `build_body` sets exactly one field; `structured_mode_sets_one_field` asserts never-both for all three modes.
- T-01-02 (info disclosure, config/api key): mitigated — localhost-only base_urls, dummy `"local"` api key, no remote path, no real secret persisted.
- T-01-03 (DoS, model on capture path): mitigated — no `llm::` import in `harness/` (grep-asserted); verbs are not reachable from capture.
- T-01-SC (cargo installs): outstanding — legitimacy gate deferred to Plan 06 as planned; no live use yet.
- No NEW security surface beyond the plan's threat_model was introduced (no network call is enabled; verbs are placeholders).

## Next Phase Readiness
- Plan 02 (parse): fill `OpenAiCompatBackend::parse` with the live constrained decode + jsonschema backstop against `ParseOut`; the trait, `build_body`, and `EMBED_DIM` seams are ready.
- Plan 03 (embed): fill `embed` (EMBED_DIM-asserted) + the `embed.rs` sqlite-vec backfill driver.
- Plan 04 (eval CLI): fill `eval/{fixtures,score,report}` + the clap CLI; `StubBackend` is ready as the `--stub` dry-run.
- Plan 05 (availability): fill `availability.rs` probe + transition event; `Availability` enum is ready.
- Plan 06: blocking-human package-legitimacy verification of the four [ASSUMED] crates before any live model use.

---
*Phase: 01-model-harness*
*Completed: 2026-06-15*

## Self-Check: PASSED

- FOUND: src-tauri/src/llm/mod.rs, backend.rs, config.rs, openai_compat.rs, stub.rs, embed.rs, availability.rs, eval/mod.rs, eval/fixtures.rs, eval/score.rs, eval/report.rs
- FOUND commit c78dccb (Task 1)
- FOUND commit aa1530f (Task 2)
- FOUND commit a004e61 (Task 3)
- Full suite green: `cargo test` 29 passed, 0 failed; harness imports no llm code.
