---
phase: 1
slug: model-harness
status: draft
nyquist_compliant: true
wave_0_complete: false
created: 2026-06-15
---

# Phase 1 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Transcribed from 01-RESEARCH.md §Validation Architecture.

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in `#[test]` / `cargo test` (Phase 0 precedent — named test modules matched by filter strings) |
| **Config file** | none — Cargo's built-in test harness; `[lib] doctest = false` already set |
| **Quick run command** | `cargo test --lib llm::` |
| **Full suite command** | `cargo test` (all Phase 0 + Phase 1 tests, default features, model-free) |
| **Estimated runtime** | ~30 seconds (model-free; stub backends, no network) |

---

## Sampling Rate

- **After every task commit:** Run `cargo test --lib llm::` (fast, model-free; stub backends)
- **After every plan wave:** Run `cargo test` (full suite incl. Phase 0 regression)
- **Before `/gsd-verify-work`:** Full suite green + the live eval gate run against the default model (human-verify — Plan 06 — if no live server in CI)
- **Max feedback latency:** ~30 seconds

---

## Per-Task Verification Map

| Task ID | Plan | Wave | Requirement | Threat Ref | Secure Behavior | Test Type | Automated Command | File Exists | Status |
|---------|------|------|-------------|------------|-----------------|-----------|-------------------|-------------|--------|
| 01-01-01 | 01 | 1 | MODEL-01, MODEL-03 | — | EMBED_DIM locked at 512; trait/types compile | unit | `cargo build --lib && cargo test --lib llm::backend::embed_dim_is_512 -- --exact` | ❌ W0 | ⬜ pending |
| 01-01-02 | 01 | 1 | MODEL-01 | — | Backend = config (URL+model); separate embed config | unit | `cargo test --lib llm::config::` | ❌ W0 | ⬜ pending |
| 01-01-03 | 01 | 1 | MODEL-01, MODEL-03 | T-01-10 | OpenAiCompatBackend build_body single-field selection; StubBackend | unit | `cargo test --lib llm::openai_compat:: llm::stub::` | ❌ W0 | ⬜ pending |
| 01-02-01 | 02 | 2 | MODEL-03 | T-01-10 | jsonschema backstop rejects schema-violating output before deserialize | unit | `cargo test --lib llm::openai_compat::schema_backstop_rejects_invalid llm::openai_compat::parse_decode_validates_then_deserializes` | ❌ W0 | ⬜ pending |
| 01-02-02 | 02 | 2 | MODEL-04 | — | Hand-authored parse gold JSONL loads + parses (D-12) | unit | `cargo test --lib llm::eval::fixtures::gold_loads_and_parses && wc -l eval/parse.gold.jsonl` | ❌ W0 | ⬜ pending |
| 01-02-03 | 02 | 2 | MODEL-04 | — | Value accuracy scored field-level with normalization (not parse rate) | unit | `cargo test --lib llm::eval::value_accuracy_field_level llm::eval::score_counts_per_field` | ❌ W0 | ⬜ pending |
| 01-03-01 | 03 | 2 | MODEL-06 | — | Reserved vec0 table created at dim 512 (D-09) + registered | unit | `cargo test --lib store::vec_table_exists_at_dim_512 && grep -c "0004" src-tauri/src/store/mod.rs` | ❌ W0 | ⬜ pending |
| 01-03-02 | 03 | 2 | MODEL-06 | — | embed verb asserts dim==512; vec insert round-trips | unit | `cargo test --lib llm::embed::embed_dim_is_512 store::vec_insert_round_trips` | ❌ W0 | ⬜ pending |
| 01-03-03 | 03 | 2 | MODEL-06 | — | One-shot backfill writes ONLY derived vectors (D-10); idempotent/documented | unit | `cargo test --lib llm::embed::backfill_writes_only_derived llm::embed::backfill_is_idempotent_or_documented` | ❌ W0 | ⬜ pending |
| 01-04-01 | 04 | 3 | MODEL-03, MODEL-04 | T-01-10 | clarify/route grammar+schema-constrained; route value-accuracy scored | unit | `cargo test --lib llm::eval::route_value_accuracy_field_level llm::openai_compat::route_decode_validates_then_deserializes && python3 -m json.tool …/clarify_route.schema.json` | ❌ W0 | ⬜ pending |
| 01-04-02 | 04 | 3 | MODEL-04 | T-01-12 | Adoption gate = per-verb floor AND no-regression; Report round-trips JSON | unit | `cargo test --lib llm::eval::gate_floor_and_no_regression llm::eval::report_round_trips_json` | ❌ W0 | ⬜ pending |
| 01-04-03 | 04 | 3 | MODEL-02 | T-01-11 | Operator-facing CLI; model-free `--stub --output` dry run writes a valid report | unit + build | `cargo build --bin eval && cargo run --bin eval -- --help && cargo run --bin eval -- --stub --output /tmp/eval-test.json && python3 -m json.tool /tmp/eval-test.json` | ❌ W0 | ⬜ pending |
| 01-05-01 | 05 | 3 | MODEL-05 | T-01-13 | availability transition emits "model-returned" only on Unreachable→Reachable | unit | `cargo test --lib llm::availability::emits_on_transition_only` | ❌ W0 | ⬜ pending |
| 01-05-02 | 05 | 3 | MODEL-05, CAP-04 | T-01-14 | capture works with model killed; capture imports nothing from `llm::` | unit | `cargo test --lib capture::offline_with_process_killed` (extends existing Phase 0 test) | ✅ (extend) | ⬜ pending |
| 01-05-03 | 05 | 3 | MODEL-05 | T-01-13, T-01-15 | UI-readable `availability_status` command returns the managed flag (not constant); probe timer wired | unit + build | `cargo test --lib commands::llm::availability_status_returns_managed_flag && cargo build --lib && grep -c "availability_status" …/lib.rs && grep -c "ModelFreeIndicator" src/App.tsx` | ❌ W0 | ⬜ pending |
| 01-06-01 | 06 | 4 | MODEL-02, MODEL-04, MODEL-06 | T-01-SC | [ASSUMED] crate legitimacy gate (blocking-human, never auto-approvable) | manual (human-verify) | crates.io provenance + `cargo tree -p async-openai` (no automated test — supply-chain human gate) | n/a | ⬜ pending |
| 01-06-02 | 06 | 4 | MODEL-04 | T-01-16 | MLX-vs-llama.cpp spike; measured baseline sets per-verb floors | manual (human-verify) | live: `cargo run --bin eval -- --backend …`; re-assert `cargo test --lib llm::eval::gate_floor_and_no_regression` after floors transcribed | n/a | ⬜ pending |
| 01-06-03 | 06 | 4 | MODEL-06, MODEL-02 | T-01-17 | Live on-device embedding backfill + cross-hardware benchmark row + standing exit check | manual (human-verify) | live backfill + benchmark CLI + capture-with-model-killed (no automated CI test — requires live server + on-device run) | n/a | ⬜ pending |

*Status: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky*

---

## Wave 0 Requirements

Phase 0 already established the `cargo test` harness (`[lib] doctest = false`; named test modules; the `capture::offline_with_process_killed` test). No framework install is needed — Cargo's built-in test harness covers all phase requirements. The "❌ W0" markers above mean the named test does not yet exist and is created by its task (RED-first, TDD) within the same plan, not by a separate Wave 0 plan.

New test stubs/fixtures introduced by their owning tasks (no standalone Wave 0 plan required):

- [ ] `llm/backend.rs` — `embed_dim_is_512` (Plan 01-01 Task 1)
- [ ] `llm/config.rs` — config-selected backend tests (Plan 01-01 Task 2)
- [ ] `llm/openai_compat.rs` — build_body single-field; `schema_backstop_rejects_invalid`; parse/route `*_decode_validates_then_deserializes` (Plans 01-01/01-02/01-04)
- [ ] `llm/stub.rs` — StubBackend (test-only `LlmBackend` impl so the gate/runner are CI-testable without a live model) (Plan 01-01 Task 3)
- [ ] `llm/eval/fixtures.rs` — `gold_loads_and_parses`; `RouteGold`/`load_route_gold` (Plans 01-02/01-04)
- [ ] `llm/eval/score.rs` — `value_accuracy_field_level`, `score_counts_per_field`, `route_value_accuracy_field_level` (Plans 01-02/01-04)
- [ ] `llm/eval/mod.rs` — `gate_floor_and_no_regression` (Plan 01-04 Task 2)
- [ ] `llm/eval/report.rs` — `report_round_trips_json` (Plan 01-04 Task 2)
- [ ] `eval/parse.gold.jsonl` + `eval/clarify_route.gold.jsonl` — small but trustworthy gold fixtures (test data) (Plans 01-02/01-04)
- [ ] `store/` — `vec_table_exists_at_dim_512`, `vec_insert_round_trips` (Plan 01-03)
- [ ] `llm/embed.rs` — `embed_dim_is_512`, `backfill_writes_only_derived`, `backfill_is_idempotent_or_documented` (Plan 01-03)
- [ ] `llm/availability.rs` — `emits_on_transition_only` (Plan 01-05 Task 1)
- [ ] `commands/llm.rs` — `availability_status_returns_managed_flag` (Plan 01-05 Task 3)
- [ ] Extend `capture::offline_with_process_killed` to assert the capture path imports nothing from `llm::` (Plan 01-05 Task 2)

---

## Manual-Only Verifications

These require a live `/v1` model server and/or on-device hardware that is not available model-free in CI. They are the Plan 01-06 blocking human-verify checkpoints (mirroring the Phase 0 whisper/voice live-verify precedent).

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| [ASSUMED] crate legitimacy (async-openai, jsonschema, clap, async-trait) | MODEL-01/03 (supply chain) | Supply-chain trust decision; never auto-approvable | Plan 01-06 Task 1: confirm each crate on crates.io (repo, version, download history); `cargo tree -p async-openai` for typosquats; STOP + escalate any [SUS] crate |
| MLX-vs-llama.cpp-Metal constrained-decoding routing + measured floor baseline | MODEL-04 (D-02/D-03/D-14) | Requires two real `/v1` servers running; floors must be measured, not guessed | Plan 01-06 Task 2: run eval CLI against MLX and llama.cpp-Metal; compare per-verb value accuracy; record `eval-baseline.json`; transcribe floors into eval/mod.rs; re-run `cargo test --lib llm::eval::gate_floor_and_no_regression` |
| Live on-device embedding backfill writes dim-512 derived vectors | MODEL-06 (D-09/D-10) | Requires a live `/v1/embeddings` server + EmbeddingGemma weights + the real `.db` | Plan 01-06 Task 3: backfill over the real db; confirm dim-512 vectors land in vec_items and source items/op_log are unchanged (derived-only) |
| Cross-hardware benchmark row (latency, parse-validity, value-accuracy, peak mem, ttft) | MODEL-02 (D-19) | Requires live timing against a real model on real hardware | Plan 01-06 Task 3: run benchmark CLI; confirm ≥ 1 populated {model,backend,hardware} row with all D-19 + Pitfall 6 columns |
| Standing exit check — capture works with the model process killed | CAP-04, MODEL-05 (D-17) | Requires killing a live model server and exercising the global-hotkey capture flow end-to-end | Plan 01-06 Task 3 step 4: kill the model server, capture a thought, confirm it lands in the inbox instantly |

---

## Validation Sign-Off

- [x] All tasks have `<automated>` verify or are explicit manual/human-verify (Plan 01-06) with documented instructions
- [x] Sampling continuity: no 3 consecutive auto tasks without automated verify (every 01-01..01-05 task has a `cargo test`/`cargo build`+test command)
- [x] Wave 0 covered by per-task RED-first test creation (no standalone Wave 0 plan needed — Phase 0 cargo test harness exists)
- [x] No watch-mode flags
- [x] Feedback latency < 30s
- [x] `nyquist_compliant: true` set in frontmatter

**Approval:** approved 2026-06-15
