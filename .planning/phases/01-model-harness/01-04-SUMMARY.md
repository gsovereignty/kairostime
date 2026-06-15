---
phase: 01-model-harness
plan: 04
subsystem: llm
tags: [clarify-route, gbnf, json-schema, jsonschema-backstop, value-accuracy, adoption-gate, no-regression, eval-cli, clap, cross-hardware-report, gold-fixtures]

# Dependency graph
requires:
  - phase: 01-model-harness
    plan: 02
    provides: "the parse-verb pattern this plan mirrors for clarify_route — validate_against_schema (reused verbatim for the route schema), the decode-validate-BEFORE-deserialize contract, the include_str! gold-embedding + fail-loud loader, the FieldScore/value_accuracy field-level scorer"
  - phase: 01-model-harness
    plan: 03
    provides: "the embed/storage path (no file overlap); the StubBackend the eval CLI --stub dry-run drives"
  - phase: 01-model-harness
    plan: 01
    provides: "the LlmBackend trait (parse/clarify_route/embed/available), RouteOut shape, build_body single-field selection, StubBackend, the empty eval/{mod,report} placeholders this plan fills, and the four [ASSUMED] crates (async-openai, jsonschema, async-trait, clap) — clap is consumed by this plan's CLI"
provides:
  - "clarify_route.gbnf + clarify_route.schema.json: structure-only GBNF + mirrored Draft 2020-12 schema (classification enum + targets array), both include_str!-embedded (D-06)"
  - "decode_route(raw) -> Result<RouteOut, LlmError>: validate-against-schema BEFORE deserialize — schema-violating route output never becomes a trusted RouteOut (T-01-10); reuses validate_against_schema from Plan 02"
  - "score_route(out, gold) -> Vec<FieldScore>: classification enum-match + order-independent target-SET match normalization (value not parse-rate, T-01-12)"
  - "clarify_route.gold.jsonl + RouteGold + load_route_gold(): hand-authored, inspectable, fail-loud route gold (10 records, all five GTD classifications + target-resolution; D-12)"
  - "gate(candidate, incumbent, floors) -> GateDecision: per-verb hard floor AND no-regression vs incumbent; Adopt only if every verb clears BOTH (D-14, MODEL-04)"
  - "PLACEHOLDER_FLOORS + placeholder_floors(): code-owned per-verb floor table marked baseline-set-in-Plan-06 (Open Question 3 — floors measured, never guessed)"
  - "Report + ReportRow: serde round-trippable per {model,backend,hardware}xverb rows (latency, parse_validity, value_accuracy, peak_memory_mb, time_to_first_token_ms) + to_table/to_json/to_jsonl (D-19, Pitfall 6)"
  - "bin/eval.rs: clap CLI that replays each verb per {model,backend,hardware}, times with std::time::Instant, runs the gate, emits a table + portable report; --stub is a model-free offline dry run; NOT a Tauri command (D-18/T-01-11)"
affects: [01-06-package-legitimacy, phase-02-clarify-organize, phase-03-engage-surface]

# Tech tracking
tech-stack:
  added: []
  patterns: ["mirror-the-verb: clarify_route grammar/schema/gold/decode/scorer all mirror parse's, reusing the schema-parameterized validate_against_schema backstop verbatim", "adoption gate = pure logic over plain maps (per-verb floor AND no-regression), no model/network", "code-owned floor table marked baseline-set-in-Plan-06 (floors derived from a measured run, never guessed)", "cross-hardware report: hardware is a first-class row column so one populated machine + the schema proves the multi-hardware capability (Pitfall 6 / Open Question 2)", "operator-facing eval is a SEPARATE bin outside the Tauri command surface; std::time::Instant timing, not literal criterion (A1)", "value-not-parse-rate: order-independent target-SET match for the route verb, mirroring parse's calendar-day date equality"]

key-files:
  created:
    - "src-tauri/src/llm/grammars/clarify_route.gbnf"
    - "src-tauri/src/llm/grammars/clarify_route.schema.json"
    - "src-tauri/eval/clarify_route.gold.jsonl"
    - "src-tauri/src/bin/eval.rs"
  modified:
    - "src-tauri/src/llm/openai_compat.rs"
    - "src-tauri/src/llm/eval/fixtures.rs"
    - "src-tauri/src/llm/eval/score.rs"
    - "src-tauri/src/llm/eval/mod.rs"
    - "src-tauri/src/llm/eval/report.rs"
    - "src-tauri/Cargo.toml"

key-decisions:
  - "clarify_route mirrors parse exactly: structure-only GBNF + mirrored schema (classification enum, targets array of free-text ids), decode_route validates-BEFORE-deserialize, and reuses Plan 02's schema-parameterized validate_against_schema verbatim (D-06/D-07/T-01-10)"
  - "score_route matches targets as a SET (order-independent, trimmed) and classification by enum normalization (reusing the parse scorer's case/space helper) — value not surface order, the route analog of parse's calendar-day date equality (D-13/T-01-12)"
  - "the adoption gate is PURE logic over plain BTreeMaps: Adopt only when, for EVERY verb, candidate >= floor AND candidate >= incumbent; any verb below floor OR regressing rejects, one reason per failing verb (D-14)"
  - "floors are a code-owned PLACEHOLDER_FLOORS constant (mirrors SOFT_TICKLER_KINDS) marked baseline-set-in-Plan-06 — Open Question 3: floors are derived from the MEASURED incumbent run, never guessed; the no-regression half still bites against the incumbent even with placeholder 0.0 floors"
  - "Report carries hardware as a first-class row column with peak_memory_mb + time_to_first_token_ms (Pitfall 6) so the cross-hardware comparison is in the schema even when one machine is populated; Deserialize added (unlike views.rs UI-only rows) because the artifact round-trips"
  - "the eval CLI is a SEPARATE bin (src/bin/eval.rs), NOT a Tauri command — never registered in the invoke_handler (D-18/T-01-11); --stub is a fully-offline model-free dry run, the LIVE model run is the Plan 06 human-verify"
  - "the CLI times with std::time::Instant, not literal criterion (RESEARCH A1 — clap CLI is primary, criterion optional)"

patterns-established:
  - "Mirror-the-verb: a second structured verb reuses the first's entire discipline (grammar/schema/gold/decode-backstop/field-scorer) and the shared schema-parameterized backstop"
  - "Adoption gate as pure logic: per-verb floor AND no-regression over plain maps, model-free testable across all four decision cases"
  - "Floors are baseline-derived, not guessed: a code-owned placeholder table marked for Plan 06 to overwrite from a measured incumbent run"
  - "Cross-hardware report: hardware is a row dimension so multi-machine comparison is schema-native; one populated row proves the capability"

requirements-completed: [MODEL-02, MODEL-04]

# Metrics
duration: ~14min
completed: 2026-06-15
---

# Phase 01 Plan 04: Eval Gate + Cross-Hardware Benchmark CLI Summary

**The harness closed with its proof: a second structured verb (clarify/route) added with the same grammar+schema+gold+value-accuracy discipline as parse, an adoption gate that adopts a candidate only when EVERY verb clears a per-verb floor AND does not regress vs the incumbent (floors marked baseline-set-in-Plan-06), and an operator-facing clap CLI that replays each verb per {model,backend,hardware}, times with std::time::Instant, runs the gate, and emits a human table + a portable round-trippable JSON/JSONL report — the whole thing exercised model-free against the StubBackend (`--stub --output`, fully offline).**

## Performance

- **Duration:** ~14 min
- **Completed:** 2026-06-15
- **Tasks:** 3
- **Files modified:** 10 (4 created, 6 modified)

## Accomplishments
- Authored `clarify_route.gbnf` + `clarify_route.schema.json` mirroring the parse assets: structure-only (Pitfall 1) with the `classification` enum (`next_action`/`project`/`reference`/`someday`/`waiting_for`) and a `targets` array of permissive free-text ids; both `include_str!`-embedded (D-06).
- Hand-authored `eval/clarify_route.gold.jsonl` (10 records spanning all five GTD classifications, with empty-targets and resolved-target cases) and added `RouteGold` + `load_route_gold()` (fail-loud per line, D-12).
- Wired `decode_route` (validate-against-`clarify_route.schema.json` BEFORE deserialize) reusing Plan 02's schema-parameterized `validate_against_schema` verbatim, and attached `build_body` (grammar XOR response_format, never both — D-07) to the `clarify_route` verb body. Schema-violating route output is rejected as `LlmError::SchemaValidation`, never a trusted `RouteOut` (T-01-10).
- Added `score_route`: classification by enum normalization (reusing the parse scorer's case/space helper) + `targets` by order-independent SET match — value not parse-rate (T-01-12).
- Implemented the adoption `gate` as PURE logic: `Adopt` only when, for EVERY verb, `candidate >= floor` AND `candidate >= incumbent`; otherwise `Reject` with one reason per failing verb (D-14). `PLACEHOLDER_FLOORS` is a code-owned constant (mirrors `SOFT_TICKLER_KINDS`) explicitly marked baseline-set-in-Plan-06 (Open Question 3).
- Built the serde `Report`/`ReportRow`: per {model,backend,hardware}×verb rows with `latency_ms`, `parse_validity`, `value_accuracy`, `peak_memory_mb`, `time_to_first_token_ms` (Pitfall 6), plus `to_table`/`to_json`/`to_jsonl` (D-19); round-trips JSON to an equal value.
- Built `src/bin/eval.rs`: a clap CLI replaying both verbs per {model,backend,hardware}, timing each call with `std::time::Instant` (not criterion, A1), aggregating into a `Report`, running the gate, and emitting the human table (stdout) + portable report (`--output`, `--format json|jsonl`). `--stub` is a fully-offline model-free dry run; the bin is NOT registered in the Tauri `invoke_handler` (D-18/T-01-11).
- Registered `[[bin]] name = "eval"` in `Cargo.toml` ADD-only — Plan 01-01's `[dependencies]` are preserved unchanged.
- Full model-free suite green (47 passed, 0 failed); build warning-free; `--stub --output` dry run validated offline (REPORT_OK + JSONL_OK).

## Task Commits

Each task was committed atomically:

1. **Task 1: clarify/route verb — GBNF + schema + gold + decode-with-backstop + scorer** — `b82efb3` (feat)
2. **Task 2: adoption gate (per-verb floor AND no-regression) + serde Report** — `ecb9e7e` (feat)
3. **Task 3: operator-facing eval/benchmark CLI bin (clap, Instant, table + report)** — `cf9d043` (feat)

_TDD note: Tasks 1–2 are tagged `tdd="true"` but `workflow.tdd_mode` is **false** in config.json, so the RED/GREEN gate is inactive for this phase. Each task's behavior tests are committed in the same `feat` commit as the code they pin (consistent with Plans 01–03). Task 3 is `type="auto"` (no tdd). See TDD Gate Compliance below._

## Files Created/Modified
- `src-tauri/src/llm/grammars/clarify_route.gbnf` — created; structure-only GBNF for the route verb (D-06).
- `src-tauri/src/llm/grammars/clarify_route.schema.json` — created; Draft 2020-12 mirror; the D-07 route backstop schema.
- `src-tauri/eval/clarify_route.gold.jsonl` — created; 10 hand-authored input→expected RouteOut records.
- `src-tauri/src/bin/eval.rs` — created; the operator-facing clap eval/benchmark CLI (separate bin, not a Tauri command).
- `src-tauri/src/llm/openai_compat.rs` — `CLARIFY_ROUTE_GBNF`/`CLARIFY_ROUTE_SCHEMA_JSON` embeds, `clarify_route_schema()`, `decode_route`, wired the `clarify_route` verb, `route_decode_validates_then_deserializes` test.
- `src-tauri/src/llm/eval/fixtures.rs` — `RouteGold` + `load_route_gold()` (include_str!, fail-loud).
- `src-tauri/src/llm/eval/score.rs` — `score_route` + `targets_match` set-normalization, `route_value_accuracy_field_level` test.
- `src-tauri/src/llm/eval/mod.rs` — filled the placeholder root: `EVAL_VERBS`, `PLACEHOLDER_FLOORS`/`placeholder_floors`, `PerVerbAccuracy`/`PerVerbFloor`, `GateDecision`, `gate`, `gate_floor_and_no_regression` test.
- `src-tauri/src/llm/eval/report.rs` — filled the placeholder: `ReportRow`/`Report` (serde round-trip) + `to_table`/`to_json`/`to_jsonl`, `report_round_trips_json` test.
- `src-tauri/Cargo.toml` — added the `[[bin]] name = "eval"` entry only; `[dependencies]` preserved.

## Decisions Made
- Mirrored parse end-to-end for clarify_route and reused `validate_against_schema` verbatim (the schema-parameterized backstop Plan 02 built for exactly this).
- Made `score_route` compare `targets` as a SET (order-independent, trimmed) so the gate measures which links were resolved, not their surface order — the route analog of parse's calendar-day date equality.
- Kept the gate pure logic over plain `BTreeMap`s with placeholder floors marked baseline-set-in-Plan-06; the no-regression half bites now, the absolute floor is calibrated from a measured run in Plan 06.
- Added `Deserialize` to the Report (unlike views.rs UI-only rows) because the portable artifact must round-trip.
- Kept the CLI a separate bin outside the Tauri command surface and used `std::time::Instant` (not criterion) per RESEARCH A1.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Cargo.toml `[[bin]]` insertion initially split the `[lib]` block**
- **Found during:** Task 3 (registering the eval bin)
- **Issue:** The first edit placed the `[[bin]]` table BETWEEN `[lib]`'s `crate-type` and its `doctest = false`, which would have re-homed `doctest = false` (and its comment) onto the `[[bin]]` target rather than `[lib]`.
- **Fix:** Moved the `[[bin]]` table to AFTER the complete `[lib]` block (after `doctest = false`). No dependency or existing entry changed — the `[dependencies]` Plan 01-01 populated are intact (`grep -c "async-openai\|jsonschema\|clap"` = 6 ≥ 3).
- **Files modified:** src-tauri/Cargo.toml
- **Verification:** `cargo build --bin eval` succeeds; `cargo test --lib` 47 passed.
- **Committed in:** cf9d043 (Task 3 commit)

**2. [Rule 1 - Cleanup] unused `value_accuracy` import in the CLI**
- **Found during:** Task 3 (warning-free build check)
- **Issue:** The CLI aggregates per-verb accuracy via raw field tallies (`correct_fields / total_fields`) rather than the `value_accuracy` helper, leaving an unused-import warning the project keeps the build free of.
- **Fix:** Removed `value_accuracy` from the `eval::score` import line. No behavior change.
- **Files modified:** src-tauri/src/bin/eval.rs
- **Verification:** `cargo build --bin eval` warning-free.
- **Committed in:** cf9d043 (Task 3 commit)

### Test-Path Filter Note (documented, not auto-fixed)

Consistent with Plans 02/03, the no-mod.rs / own-file-test convention resolves the behavior tests at:
- `llm::eval::score::route_value_accuracy_field_level` (the `score` file segment), `llm::eval::report::report_round_trips_json` (the `report` file segment), and `llm::openai_compat::openai_compat::route_decode_validates_then_deserializes` (the doubled segment). `gate_floor_and_no_regression` resolves at exactly `llm::eval::gate_floor_and_no_regression` (it lives at the eval/mod.rs top level).
- All required behavior tests EXIST, are named per the plan, and PASS; the plan's broad `<verification>` filters (`llm::eval::`, `llm::openai_compat::`) match them as contiguous substrings. The per-task acceptance commands using bare test names were run via the test-binary arg list (`cargo test --lib -- <name> <name>`), which matches on the suffix.

### Acceptance-grep note (documented)

`grep -c "struct Report" src/llm/eval/report.rs` returns 2 (the plan expected 1) because `struct ReportRow` also matches the substring `struct Report`. The substantive requirement — a single serde-serializable `Report` struct with the latency/parse_validity/value_accuracy + peak/ttft fields — holds; `ReportRow` is its per-row element. No deviation in behavior.

---

**Total deviations:** 2 auto-fixed (1 blocking Cargo.toml structuring, 1 cleanup) + 2 documented notes.
**Impact on plan:** Both fixes necessary for a correct, warning-free crate. No scope creep — no new dependency, no architectural change, no `mod.rs` of the llm tree edited beyond filling the Plan-01-declared `eval/{mod,report}` placeholders this plan owns.

## TDD Gate Compliance

Tasks 1–2 are tagged `tdd="true"`, but `workflow.tdd_mode` is **false** in config.json, so the plan-level RED/GREEN/REFACTOR gate and the MVP+TDD runtime gate are inactive for this phase. Each task's behavior tests are committed in the same `feat` commit as the code they pin. No separate `test(...)` RED commit precedes the `feat(...)` commits — expected given `tdd_mode: false` (consistent with Plans 01–03). Task 3 is `type="auto"` (no tdd tag).

## Issues Encountered
- None beyond the two auto-fixed deviations and the two documented notes above.

## User Setup Required
None — no external service configuration. The whole plan is model-free: the eval CLI's `--stub` path drives the `StubBackend` (no network, no model) and the live verb HTTP POSTs remain later-wave placeholders. The four [ASSUMED] crates (async-openai, jsonschema, async-trait, clap) remain a **blocking-human package-legitimacy checkpoint in Plan 06 BEFORE any LIVE model use**; this plan adds no new dependency and exercises no live model/network. The LIVE eval run against a real model on real hardware (which sets the concrete per-verb floors from the measured incumbent baseline) is the Plan 06 human-verify step.

## Threat Surface Notes
- T-01-10 (tampering, clarify_route decoded output): mitigated — `decode_route` validates raw output against `clarify_route.schema.json` via `validate_against_schema` BEFORE deserializing; `route_decode_validates_then_deserializes` proves an out-of-enum classification, a non-string target, and malformed JSON are all rejected as `LlmError::SchemaValidation`, never a trusted `RouteOut`.
- T-01-11 (elevation of privilege, eval CLI reachable from UI): mitigated — the CLI is a separate `bin/eval.rs`, NOT registered in the Tauri `invoke_handler` (`grep -c "eval" src/lib.rs` = 0); no UI feature wiring (D-18).
- T-01-12 (spoofing, weak model adopted on parse-rate): mitigated — the gate requires per-verb VALUE-accuracy floor AND no-regression vs the incumbent (`gate_floor_and_no_regression` covers below-floor, regression, clears-both, clears-floor-but-regresses); `score_route` measures value (enum + target-set), not parse-rate. The concrete floors are set from the measured baseline in Plan 06.
- No NEW security surface beyond the plan's threat_model: no network is enabled (the live verb POSTs are placeholders; `--stub` is offline); the eval CLI is deliberately outside the command surface; no new schema at a trust boundary.

## Next Phase Readiness
- Plan 06 (live verify + package legitimacy): the blocking-human legitimacy gate for the four [ASSUMED] crates runs BEFORE the first live model use; the LIVE eval run drives `bin/eval` (without `--stub`) against a real backend, MEASURES the incumbent per-verb value-accuracy, and overwrites `PLACEHOLDER_FLOORS` with the baseline-derived floors. `peak_memory_mb`/`time_to_first_token_ms` are populated on the live run.
- Phase 2 (clarify/organize): consumes `clarify_route` (the decode contract + scorer are proven) — its only new work is the live verb HTTP POST through `decode_route`.
- The cross-hardware report schema is ready: a second machine is an additional set of rows, no schema change.

---
*Phase: 01-model-harness*
*Completed: 2026-06-15*

## Self-Check: PASSED

- FOUND: src-tauri/src/llm/grammars/clarify_route.gbnf, clarify_route.schema.json, eval/clarify_route.gold.jsonl, src/bin/eval.rs, openai_compat.rs, eval/fixtures.rs, eval/score.rs, eval/mod.rs, eval/report.rs
- FOUND commit b82efb3 (Task 1)
- FOUND commit ecb9e7e (Task 2)
- FOUND commit cf9d043 (Task 3)
- Full model-free suite green: `cargo test --lib` 47 passed, 0 failed; build warning-free; `cargo build --bin eval` succeeds; `cargo run --bin eval -- --stub --output` writes a valid JSON/JSONL report offline (REPORT_OK + JSONL_OK); `grep -c "eval" src/lib.rs` = 0 (not a Tauri command).
