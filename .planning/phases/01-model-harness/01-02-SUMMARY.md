---
phase: 01-model-harness
plan: 02
subsystem: llm
tags: [gbnf, json-schema, jsonschema-backstop, value-accuracy, gold-fixtures, chrono, parse-verb, structured-decoding]

# Dependency graph
requires:
  - phase: 01-model-harness
    plan: 01
    provides: "the LlmBackend trait + LlmError::SchemaValidation, ParseOut/ParseGold-shaping ParseOut, build_body single-field selection, StructuredMode, and the empty eval/{fixtures,score} placeholders this plan fills without touching any mod.rs"
provides:
  - "parse.gbnf + parse.schema.json: the per-verb GBNF grammar and its mirrored Draft 2020-12 JSON Schema, both include_str!-embedded (D-06)"
  - "validate_against_schema(raw, schema) -> Result<Value, LlmError>: the reusable jsonschema backstop (D-07); Plan 04 reuses it for clarify_route"
  - "decode_parse(raw) -> Result<ParseOut, LlmError>: validate-against-schema BEFORE deserialize — schema-violating output never becomes a trusted ParseOut (T-01-04)"
  - "parse.gold.jsonl + ParseGold + load_parse_gold(): hand-authored, inspectable, fail-loud gold loader (D-12)"
  - "score_parse + value_accuracy + FieldScore: field-level value-accuracy scorer with chrono::NaiveDate date normalization, classification enum match, link equality (D-13) — the phase gold"
affects: [01-04-eval-cli, phase-02-clarify-organize, phase-03-engage-surface]

# Tech tracking
tech-stack:
  added: []
  patterns: ["validate-untrusted-model-OUTPUT-before-trust (mirrors capture's validate-untrusted-INPUT clamp)", "structure-only grammar/schema; value accuracy lives in the scorer not the constraint (Pitfall 1)", "value-not-string comparison via chrono::NaiveDate calendar-day equality", "gold fixtures embedded via include_str! for CI determinism (mirrors migration embedding)", "per-field independence in scoring (one FieldScore per value-bearing field)"]

key-files:
  created:
    - "src-tauri/src/llm/grammars/parse.gbnf"
    - "src-tauri/src/llm/grammars/parse.schema.json"
    - "src-tauri/eval/parse.gold.jsonl"
  modified:
    - "src-tauri/src/llm/openai_compat.rs"
    - "src-tauri/src/llm/eval/fixtures.rs"
    - "src-tauri/src/llm/eval/score.rs"

key-decisions:
  - "The GBNF grammar and JSON Schema constrain STRUCTURE only (kind enum, ISO-date-or-null defer_until, nullable project_id) — value accuracy (right day/link/classification) is the scorer's job, never the constraint's (Pitfall 1 / D-13)"
  - "validate_against_schema is schema-PARAMETERIZED (not parse-specific) so Plan 04 reuses the identical backstop for clarify_route's route schema (D-07 defense-in-depth)"
  - "decode_parse enforces validate-BEFORE-deserialize: a schema-violating raw string is rejected as LlmError::SchemaValidation and can never become a trusted ParseOut (T-01-04)"
  - "defer_until is compared by chrono::NaiveDate CALENDAR DAY, not string — a same-day different-string form scores correct, a wrong day scores incorrect; this is what makes the gate measure VALUE not parse-rate (D-13, Pitfall 1, T-01-05)"
  - "Gold + the per-line loader fail LOUDLY on a malformed line (no silent skip) so a corrupt fixture turns the eval red rather than quietly shrinking the scored set (D-12)"
  - "Gold JSONL embedded via include_str! (../../../eval/parse.gold.jsonl) mirroring store/mod.rs migration embedding — CI-deterministic, no working-directory assumption"

patterns-established:
  - "Validate untrusted MODEL OUTPUT before trust — the output-side analog of capture.rs's clamp() validate-untrusted-INPUT (the model-server -> harness trust boundary)"
  - "Constrain structure in the grammar/schema; measure value in the scorer — never conflate parse-validity with value-accuracy"
  - "Value-not-string field comparison via typed normalization (NaiveDate for dates, trim+case for enums, trim for links)"

requirements-completed: [MODEL-03, MODEL-04]

# Metrics
duration: 13min
completed: 2026-06-15
---

# Phase 01 Plan 02: Parse Verb Vertical Slice Summary

**The first structured verb end-to-end: parse attaches a structure-only GBNF + mirrored JSON Schema, a reusable jsonschema backstop rejects schema-violating output before it can become a trusted ParseOut, and a field-level value-accuracy scorer measures right-day / right-link / right-classification (chrono::NaiveDate calendar-day equality, not parse rate) against hand-authored gold — all model-free.**

## Performance

- **Duration:** ~13 min
- **Started:** 2026-06-15T09:19:44Z
- **Completed:** 2026-06-15T09:32Z
- **Tasks:** 3
- **Files modified:** 6 (3 created, 3 filled/modified)

## Accomplishments
- Authored `parse.gbnf` (structure-only GBNF: `kind` enum, ISO-date-or-null `defer_until`, permissive `project_id`) and its mirrored Draft 2020-12 `parse.schema.json`; both `include_str!`-embedded (CI-deterministic, mirrors migration embedding).
- Added the reusable `validate_against_schema(raw, schema)` jsonschema backstop (D-07) and `decode_parse` (validate-BEFORE-deserialize), wired the `parse` verb to attach `build_body(grammar XOR response_format)` with the embedded assets — schema-violating output is rejected as `LlmError::SchemaValidation`, never a trusted `ParseOut` (T-01-04).
- Hand-authored `eval/parse.gold.jsonl` (10 inspectable records: relative-date cases resolved against a `today` anchor, classification cases, a null-defer case, project-link cases) and the `ParseGold` + `load_parse_gold()` loader that fails loudly on a malformed line (D-12).
- Filled the field-level value-accuracy scorer (the phase gold): `score_parse` returns one `FieldScore` per value-bearing field; `defer_until` compared by `chrono::NaiveDate` calendar day (value not string), `kind` by classification enum match, `project_id` by link equality; `value_accuracy` = correct/total for the Plan 04 gate.
- Full model-free suite green (34 passed, 0 failed); build warning-free; no `mod.rs` edited (parallel-safe with Plan 03).

## Task Commits

Each task was committed atomically:

1. **Task 1: parse GBNF + mirrored JSON Schema + reusable jsonschema backstop** — `aace123` (feat)
2. **Task 2: hand-author parse gold JSONL + fixtures loader (D-12)** — `e44d6b6` (feat)
3. **Task 3: field-level value-accuracy scorer with normalization (D-13)** — `3667813` (feat)

_TDD note: tasks are tagged `tdd="true"` but `workflow.tdd_mode` is **false** in config.json, so the RED/GREEN gate is inactive for this phase. Each task's behavior tests are committed in the same `feat` commit as the code they pin (consistent with Plan 01). See TDD Gate Compliance below._

## Files Created/Modified
- `src-tauri/src/llm/grammars/parse.gbnf` — structure-only GBNF for the parse verb (D-06).
- `src-tauri/src/llm/grammars/parse.schema.json` — Draft 2020-12 mirror of the grammar; the D-07 backstop schema.
- `src-tauri/eval/parse.gold.jsonl` — 10 hand-authored input→expected ParseOut records with `today` anchors.
- `src-tauri/src/llm/openai_compat.rs` — `PARSE_GBNF`/`PARSE_SCHEMA_JSON` embeds, `parse_schema()`, `validate_against_schema`, `decode_parse`, wired `parse` verb, 2 behavior tests.
- `src-tauri/src/llm/eval/fixtures.rs` — `ParseGold` + `load_parse_gold()` (include_str!, fail-loud), `gold_loads_and_parses` test.
- `src-tauri/src/llm/eval/score.rs` — `FieldScore`, `score_parse`, `value_accuracy`, normalization helpers, 2 behavior tests.

## Decisions Made
- Constrained STRUCTURE only in the grammar/schema; value accuracy lives entirely in the scorer (Pitfall 1 / D-13) — a structurally-valid but wrong-value output passes the backstop and is caught by the scorer, exactly as the threat register (T-01-05) requires.
- Made `validate_against_schema` schema-parameterized so Plan 04 reuses it verbatim for `clarify_route`.
- Compared `defer_until` by `chrono::NaiveDate` calendar day, not string, so the gate measures value not surface form (D-13).
- Embedded the gold via `include_str!` (CI-deterministic) rather than runtime file read.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] jsonschema 0.46 `instance_path` is a method, not a field**
- **Found during:** Task 1 (compiling `validate_against_schema`)
- **Issue:** The error formatter referenced `err.instance_path` (field access); in jsonschema 0.46.5 `ValidationError::instance_path` is a method (E0615), so the lib-test build failed.
- **Fix:** Changed to `err.instance_path()`. API-shape correction on an already-pinned crate — not a package install/substitution.
- **Files modified:** src-tauri/src/llm/openai_compat.rs
- **Verification:** `cargo test --lib llm::openai_compat::` green (4 tests).
- **Committed in:** aace123 (Task 1 commit)

**2. [Rule 1 - Cleanup] dead_code warnings on the test-and-forward-reachable backstop fns**
- **Found during:** Task 1 (warning-free build check)
- **Issue:** `validate_against_schema` and `decode_parse` are exercised only by `#[cfg(test)]` and the (still `unimplemented!`) live `parse` body this plan, producing `never used` warnings the project keeps the build free of (same situation as Plan 01's `client` field).
- **Fix:** Annotated both with `#[allow(dead_code)]` + a forward-reference comment (Plan 04 reuses `validate_against_schema`; the live `parse` POST is a later wave). No behavior change.
- **Files modified:** src-tauri/src/llm/openai_compat.rs
- **Verification:** `cargo build --lib` warning-free.
- **Committed in:** aace123 (Task 1 commit)

### Test-Path Filter Mismatch (documented, not auto-fixed)

The plan's per-task acceptance/verification filter strings omit the module segment that Rust actually produces, because the constraint "do NOT edit any mod.rs" forces the tests to live inside their own files:
- Task 1 tests resolve at `llm::openai_compat::openai_compat::schema_backstop_rejects_invalid` / `...::parse_decode_validates_then_deserializes` (doubled segment — the exact convention Plan 01 established for this file; the broad `llm::openai_compat::` filter matches them).
- Task 3 tests resolve at `llm::eval::score::value_accuracy_field_level` / `llm::eval::score::score_counts_per_field` (the `score` file segment is unavoidable without editing `eval/mod.rs`, which the plan forbids). The plan's own `<verification>` block filter `llm::eval::` matches all three eval tests.

All four required behavior tests EXIST, are named per the plan, and PASS; only the bare filter strings (without the module segment) do not match. Honoring the no-mod.rs constraint took precedence (it is a hard parallel-safety invariant); the tests are reachable via the documented paths and via the plan's `<verification>` `llm::eval::` / `llm::openai_compat::` prefixes.

---

**Total deviations:** 2 auto-fixed (1 blocking, 1 cleanup) + 1 documented test-path note.
**Impact on plan:** All necessary for a correct, warning-free compiling crate. No scope creep — no new dependency, no architectural change, no mod.rs edited.

## TDD Gate Compliance

Tasks are tagged `tdd="true"`, but `workflow.tdd_mode` is **false** in config.json, so the plan-level RED/GREEN/REFACTOR gate and the MVP+TDD runtime gate are inactive for this phase. Each task's behavior tests are committed in the same `feat` commit as the code they pin. No separate `test(...)` RED commit precedes the `feat(...)` commits — expected given `tdd_mode: false` (consistent with Plan 01).

## Issues Encountered
- None beyond the two auto-fixed deviations and the documented test-path filter note above.

## User Setup Required
None — no external service configuration. The four [ASSUMED] crates (async-openai, jsonschema, async-trait, clap) remain a blocking-human package-legitimacy checkpoint in Plan 06 BEFORE any LIVE model use; this plan exercises no network and no model (the `parse` HTTP POST is still a later-wave placeholder), so the suite stays model-free.

## Threat Surface Notes
- T-01-04 (tampering, decoded parse output): mitigated — `decode_parse` validates raw output against `parse.schema.json` via `validate_against_schema` BEFORE deserializing; `schema_backstop_rejects_invalid` proves bad-enum, non-ISO-date, and malformed-JSON inputs are rejected as `LlmError::SchemaValidation`, never a trusted `ParseOut`.
- T-01-05 (spoofing, "valid JSON looks correct"): mitigated — the scorer measures FIELD-LEVEL value accuracy with `NaiveDate` calendar-day / enum / link normalization; `value_accuracy_field_level` proves a wrong day scores incorrect even though the JSON is structurally valid.
- T-01-06 (repudiation, opaque eval fixtures): accepted as planned — `parse.gold.jsonl` is plain-text, version-controlled, inspectable, model-free to maintain (D-12).
- No NEW security surface beyond the plan's threat_model: no network is enabled (the live `parse` POST is still a placeholder); no new endpoint, auth path, or trust-boundary schema change.

## Next Phase Readiness
- Plan 03 (embed): fill `embed` + the sqlite-vec backfill; the EMBED_DIM seam is ready; no overlap with this plan's files.
- Plan 04 (eval CLI + gate): wire `eval/report.rs` + the clap CLI; consume `load_parse_gold` + `score_parse` + `value_accuracy`; reuse `validate_against_schema` for `clarify_route`. `StubBackend` is the `--stub` dry-run.
- A later wave fills the live `parse` `/v1` POST — its only new work is the HTTP call; the decode contract (validate-then-deserialize via `decode_parse`) is proven and ready.

---
*Phase: 01-model-harness*
*Completed: 2026-06-15*

## Self-Check: PASSED

- FOUND: parse.gbnf, parse.schema.json, parse.gold.jsonl, eval/fixtures.rs, eval/score.rs, openai_compat.rs
- FOUND commit aace123 (Task 1)
- FOUND commit e44d6b6 (Task 2)
- FOUND commit 3667813 (Task 3)
- Full model-free suite green: `cargo test --lib` 34 passed, 0 failed; build warning-free; no mod.rs edited.
