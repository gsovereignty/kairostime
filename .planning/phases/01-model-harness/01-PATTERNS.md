# Phase 1: Model Harness - Pattern Map

**Mapped:** 2026-06-15
**Files analyzed:** 22 (new + modified)
**Analogs found:** 21 / 22 (one file — the value-accuracy eval scorer — has no role+flow analog in the codebase)

> Phase 1 is **additive**: a new `src-tauri/src/llm/` module sibling to `harness/` and `store/`, plus one new migration, gold-fixture test data, and a quiet shadcn UI indicator. No existing source is rewritten; the only modified Rust files are `lib.rs` (module wiring + availability timer + command registration), `store/mod.rs` (register migration 0004), and `App.tsx` (mount the indicator). The dominant pattern source is `src-tauri/src/harness/voice.rs` — it already demonstrates the *exact* shape Phase 1 needs: a trait with a real (feature-gated) impl + a test-only mock, kept off the critical path.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `src-tauri/src/llm/mod.rs` | module-root | — | `src-tauri/src/harness/mod.rs` + `store/mod.rs` | exact |
| `src-tauri/src/llm/backend.rs` | trait/contract | request-response | `src-tauri/src/harness/voice.rs` (`Transcriber` trait + errors) | exact |
| `src-tauri/src/llm/openai_compat.rs` | service (HTTP client impl) | request-response | `src-tauri/src/harness/voice.rs` (`WhisperTranscriber` real impl, feature-gated) | role-match |
| `src-tauri/src/llm/config.rs` | config | — | `commands/mod.rs` `AppState` + `lib.rs` `CAPTURE_HOTKEY`/`db_path` | role-match |
| `src-tauri/src/llm/availability.rs` | service (probe + event) | event-driven | `src-tauri/src/lib.rs` `sweep_if_new_day` + tokio interval timer | role-match |
| `src-tauri/src/llm/embed.rs` | service (embed + backfill writer) | batch / transform | `src-tauri/src/harness/tickler.rs` `sweep` (read set → loop → op write) | role-match |
| `src-tauri/src/llm/grammars/parse.gbnf` | config (grammar asset) | — | `store/migrations/*.sql` (versioned `include_str!` asset) | partial |
| `src-tauri/src/llm/grammars/parse.schema.json` | config (schema asset) | — | (no analog — new asset type) | partial |
| `src-tauri/src/llm/grammars/clarify_route.gbnf` | config (grammar asset) | — | as `parse.gbnf` | partial |
| `src-tauri/src/llm/grammars/clarify_route.schema.json` | config (schema asset) | — | (no analog) | partial |
| `src-tauri/src/llm/eval/mod.rs` | service (gate logic) | transform | `src-tauri/src/harness/tickler.rs` (deterministic pure-fn module + tests) | role-match |
| `src-tauri/src/llm/eval/fixtures.rs` | utility (JSONL loader) | file-I/O | `store/mod.rs` `include_str!` + `serde_json::from_str` (in tickler tests) | partial |
| `src-tauri/src/llm/eval/score.rs` | service (field-level scoring) | transform | **none** (genuinely novel — see No Analog) | none |
| `src-tauri/src/llm/eval/report.rs` | utility (serialize report) | transform | `store/views.rs` `#[derive(Serialize)]` row structs | role-match |
| `src-tauri/src/llm/stub.rs` (test backend) | test | request-response | `src-tauri/src/harness/voice.rs` `MockTranscriber` | exact |
| `src-tauri/src/bin/eval.rs` (or `cargo run -- eval`) | route (CLI subcommand) | request-response | `src-tauri/src/main.rs` thin entry + `lib.rs::run` | partial |
| `src-tauri/src/store/migrations/0004_vec_backfill.sql` | migration | — | `store/migrations/0002_tickler.sql` | exact |
| `src-tauri/src/store/mod.rs` (MODIFY) | module-root | — | self (existing migration-registration block) | exact |
| `src-tauri/src/store/vec.rs` (MODIFY — backfill insert helper) | service (vec write) | CRUD | `store/views.rs` typed query + `store/oplog.rs apply` | role-match |
| `src-tauri/src/lib.rs` (MODIFY) | wiring | event-driven | self (`sweep_if_new_day` timer + `invoke_handler!`) | exact |
| `src/components/.../ModelFreeIndicator.tsx` | component | event-driven | `src/capture/VoiceButton.tsx` (dumb shadcn surface; `invoke` + state) | role-match |
| `src/App.tsx` (MODIFY) | component | event-driven | self (`useEffect` + `@tauri-apps/api` import + child mount) | exact |

---

## Pattern Assignments

### `src-tauri/src/llm/backend.rs` (trait/contract, request-response)

**Analog:** `src-tauri/src/harness/voice.rs` (the `Transcriber` trait + `VoiceError`) — this is the codebase's established "single trait, real impl behind a feature, test-only mock" shape, which maps 1:1 onto `LlmBackend` (RESEARCH Pattern 1 / ARCHITECTURE Pattern 2).

**Trait + error pattern to copy** (`voice.rs` lines 28-47):
```rust
pub trait Transcriber {
    fn transcribe(&self, pcm: &[f32], sample_rate: u32) -> Result<String, VoiceError>;
}

#[derive(Debug, thiserror::Error)]
pub enum VoiceError {
    #[error("audio capture failed: {0}")]
    Audio(String),
    #[error("transcription failed: {0}")]
    Transcribe(String),
    #[error("capture write failed")]
    Capture(#[from] CaptureError),
}
```
Mirror this as `pub trait LlmBackend` with `async fn parse / clarify_route / embed / available` (RESEARCH gives the exact verb signatures, lines 251-257) and an `LlmError` enum with `#[from]` variants. The codebase uses `thiserror` for layer-specific errors (also `store::StoreError` in `store/mod.rs` lines 39-45) and `anyhow` is already a dependency — match the `thiserror`-per-module convention for the typed verb errors; reserve `anyhow::Result` only at the CLI/eval boundary.

**Note on `async_trait`:** Phase 0 traits are sync; the LLM verbs are async over HTTP. `async-openai` is async, so add `async-trait` (or use the RESEARCH-shown `#[async_trait::async_trait]`). Flag for planner: confirm `async-trait` at install (not yet in Cargo.toml).

**EMBED_DIM constant lives here or in `config.rs`** — single source of truth for the migration DDL and the embed assert (Pitfall 4). Mirror the `pub const MAX_CAPTURE_LEN` pattern in `harness/capture.rs` line 19 and `SOFT_TICKLER_KINDS` in `harness/tickler.rs` line 28.

---

### `src-tauri/src/llm/stub.rs` (test backend, request-response)

**Analog:** `src-tauri/src/harness/voice.rs` `MockTranscriber` — the codebase's exact precedent for a test-only impl of the boundary trait so the whole suite stays model-free and downloads nothing (`voice.rs` docstring lines 18-22). RESEARCH Wave-0 gaps explicitly require this stub backend so the gate/runner/verbs are CI-testable without a live model.

**Pattern:** implement `LlmBackend` returning canned `ParseOut`/`RouteOut`/`Vec<f32>` (length == EMBED_DIM) and a configurable `Availability`. Keep it behind `#[cfg(test)]` like `voice.rs`'s mock, OR a non-test module if the CLI needs a dry-run mode — match `voice.rs`'s feature-gating discipline.

---

### `src-tauri/src/llm/openai_compat.rs` (service, request-response)

**Analog:** `src-tauri/src/harness/voice.rs` `WhisperTranscriber` (the real, feature-gated impl of the trait). Phase 1's real backend is HTTP not feature-gated, but the "concrete struct holding its config + a `new()` constructor + impl-the-trait" shape is identical.

**Constructor pattern** (RESEARCH Pattern 1, lines 263-270 — keep verbatim, it is VERIFIED against `async-openai` docs):
```rust
impl OpenAiCompatBackend {
    pub fn new(cfg: BackendConfig) -> Self {
        let oa = async_openai::config::OpenAIConfig::new()
            .with_api_base(&cfg.base_url)
            .with_api_key("local");
        Self { client: async_openai::Client::with_config(oa), cfg }
    }
}
```

**Structured-mode field selection** (RESEARCH Pattern 2, lines 280-289 — load-bearing: never set both `grammar` and `response_format`, D-07 / llama.cpp #11988/#11847):
```rust
match cfg.structured_mode {
    StructuredMode::Gbnf       => { body["grammar"] = serde_json::json!(gbnf); }       // llama.cpp ONLY
    StructuredMode::JsonSchema => { body["response_format"] =
        serde_json::json!({ "type": "json_schema", "json_schema": { "schema": schema } }); }
    StructuredMode::None       => {}
}
```
This is the file with the dedicated unit test `structured_mode_sets_one_field` (RESEARCH test map) — assert exactly one field is set per mode.

**Embed verb with dim assert** (RESEARCH Code Examples, lines 423-433 — the Pitfall-4 guard):
```rust
let v: Vec<f32> = resp.data[0].embedding.clone();
anyhow::ensure!(v.len() == EMBED_DIM, "embedding dim {} != {}", v.len(), EMBED_DIM);
```

**jsonschema backstop:** after every decode, validate against the verb's `.schema.json` with the `jsonschema` crate before returning (D-07). This is defense-in-depth — the analog is `harness/capture.rs::clamp` (lines 31-39) validating untrusted input before it touches the store; here it is validating untrusted model output before it is trusted.

---

### `src-tauri/src/llm/config.rs` (config, —)

**Analog:** `commands/mod.rs` `AppState` (the struct held in Tauri managed state, lines 17-23) + `lib.rs` constants/resolvers (`CAPTURE_HOTKEY` line 25, `db_path` lines 48-57).

**`BackendConfig` shape** (RESEARCH Pattern 1, lines 244-249):
```rust
pub enum StructuredMode { Gbnf, JsonSchema, None }
pub struct BackendConfig {
    pub base_url: String,
    pub model: String,
    pub structured_mode: StructuredMode,
    pub timeout_secs: u64,
}
```
**Planner flag (RESEARCH Open Question 1):** make `embed` use its **own** `BackendConfig` (separate base_url/model) — generation and embedding may be different localhost servers. Allow two backend entries. The unit test `backend_is_config_selected` (RESEARCH test map) asserts swapping is config-only. Config file format/location is Claude's discretion (D-16/CONTEXT discretion) — follow the `db_path` app-data-dir resolution convention in `lib.rs` for any on-disk config, and keep a dummy api key for localhost (D-05; no real secret per RESEARCH Runtime State Inventory).

---

### `src-tauri/src/llm/availability.rs` (service, event-driven)

**Analog:** `src-tauri/src/lib.rs` `sweep_if_new_day` (lines 31-44) + the tokio interval timer in `run()` (lines 94-106). This is the codebase's established "low-frequency timer that compares state and acts only on change, guarded against redundant runs" pattern — exactly D-17's transition-only model.

**Timer pattern to mirror** (`lib.rs` lines 97-105):
```rust
tauri::async_runtime::spawn(async move {
    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(60 * 60));
    loop {
        ticker.tick().await;
        let state = handle.state::<AppState>();
        sweep_if_new_day(&state, &SystemClock);   // guarded: acts only on day-rollover
    }
});
```
The availability probe replaces `sweep_if_new_day`: a short-timeout reachability request; emit only on transition (RESEARCH Pattern 4, lines 316-321):
```rust
pub enum Availability { Reachable, Unreachable }
if new == Availability::Reachable && last == Availability::Unreachable {
    app_handle.emit("model-returned", ())?;   // Phase 2 consumes; transition-only, no polling
}
```
Tauri event emission uses `app.emit(...)` via `tauri::Manager` (the import already used throughout `lib.rs`). Unit test `emits_on_transition_only` asserts no emit when state is unchanged. **Critical constraint (Pitfall 5):** capture must work with the model process killed — extend `harness/capture.rs::offline_with_process_killed` (lines 126-148) to assert the capture path imports nothing from `llm::`.

---

### `src-tauri/src/llm/embed.rs` (service, batch/transform)

**Analog:** `src-tauri/src/harness/tickler.rs::sweep` (lines 82-103) — the "compute a read set deterministically, loop, write derived ops" backfill shape. The embed backfill is the same: read items, embed each, write derived vectors only.

**Sweep loop pattern to mirror** (`tickler.rs` lines 89-102):
```rust
let due = store.deferred_due(&today)?;          // read set
let mut resurfaced = Vec::with_capacity(due.len());
for (id, _kind) in due {
    let op = Op::resurface(/* stamped (actor, counter) envelope */);
    store.apply(&op)?;                           // write derived only
    resurfaced.push(id);
}
```
For the backfill: read items (a new `Store` query mirroring `deferred_due` / the `views.rs` query shape), call `backend.embed(text)`, assert `len() == EMBED_DIM`, write the vector into the `vec_items` table. **The vector is derived data — never mutate the source item** (DATA-01/CAP-03; ARCHITECTURE "router writes only derived items"). Unit tests `embed_dim_is_512` and `backfill_writes_only_derived` (RESEARCH test map). The backfill is one-shot this phase; live on-create hooks are Phase 2 (D-10).

---

### `src-tauri/src/llm/eval/mod.rs` (service, transform)

**Analog:** `src-tauri/src/harness/tickler.rs` as a whole — a deterministic, model-free pure-logic module with a rich named test module (`tickler.rs` lines 105-384). The gate logic is pure: given per-verb accuracies, apply floor + no-regression.

**Gate logic** (RESEARCH Pattern 3, lines 306-307):
```rust
// value_accuracy(verb) = correct_fields / total_fields over the held-out set
// adopt(model) = for each verb: accuracy >= FLOOR[verb] AND accuracy >= incumbent_accuracy[verb]
```
Test `gate_floor_and_no_regression` (RESEARCH test map). **Floor values are derived from a measured baseline, not guessed** (D-14, RESEARCH Open Question 3) — plan a task that authors gold → runs the incumbent → sets the floor at/just-below baseline. Follow `tickler.rs`'s convention of code-owned constant sets (`SOFT_TICKLER_KINDS` line 28) for the per-verb floor table.

---

### `src-tauri/src/llm/eval/score.rs` (service, transform) — NO ANALOG

**Analog:** none — field-level value-accuracy scoring with normalization is genuinely novel (see No Analog Found). Use RESEARCH Pattern 3 directly (lines 299-305):
```rust
struct FieldScore { field: &'static str, correct: bool }
fn score_parse(out: &ParseOut, gold: &ParseGold, today: NaiveDate) -> Vec<FieldScore> {
    vec![
        FieldScore { field: "defer_until", correct: normalize_date(&out.defer_until, today) == gold.defer_until },
        FieldScore { field: "project_id",  correct: out.project_id == gold.project_id },
        FieldScore { field: "kind",        correct: out.kind == gold.kind },
    ]
}
```
**This is the gold of the phase (Pitfall 1):** score *value*, not parse rate — ISO-date equality (use `chrono::NaiveDate`, already a dependency) not string equality; project-link resolution; classification enum match. Test `value_accuracy_field_level`. Normalization helpers should be pure and unit-tested like the tickler's deterministic helpers.

---

### `src-tauri/src/llm/eval/fixtures.rs` (utility, file-I/O)

**Analog:** `store/mod.rs` `include_str!` migration embedding (lines 48-53) + `serde_json::from_str` deserialization (used in `tickler.rs` tests, line 296). Gold fixtures are version-controlled JSONL (D-12).

**Pattern:** load the gold JSONL (one JSON object per line → `Vec<ParseGold>` / `Vec<RouteGold>` via `serde_json::from_str` per line). The fixtures themselves (`eval/parse.gold.jsonl`, `eval/clarify_route.gold.jsonl`) are test data — small but trustworthy (RESEARCH Wave-0 gaps). Decide `include_str!`-embed vs read-from-path; for CI determinism, `include_str!` mirrors how migrations are embedded.

---

### `src-tauri/src/llm/eval/report.rs` (utility, transform)

**Analog:** `src-tauri/src/store/views.rs` row structs (lines 13-60) — `#[derive(Debug, Clone, PartialEq, Serialize)]` typed structs that cross a serialization boundary. The report records per `{model, backend, hardware} × verb`: latency, parse-validity, value-accuracy (D-19), plus peak memory + time-to-first-token (Pitfall 6).

**Pattern:** a serde-serializable `Report` struct; emit both a human-readable table (plain `println!`/`std::fmt`) and portable JSON/JSONL (`serde_json`). Test `report_round_trips_json` (RESEARCH test map). Match the `views.rs` derive convention exactly.

---

### `src-tauri/src/store/migrations/0004_vec_backfill.sql` (migration, —)

**Analog:** `src-tauri/src/store/migrations/0002_tickler.sql` — the established additive-migration shape (header comment explaining the concern + decisions, then DDL). 0004 creates the reserved `vec0` table that Phase 0 deliberately did NOT create (`store/vec.rs` docstring lines 4-6 confirms shape reserved, table not yet created; RESEARCH Runtime State Inventory verifies no vec DDL in 0001-0003).

**DDL** (RESEARCH lines 441-444 — dim MUST equal EMBED_DIM=512, D-09 / Pitfall 4):
```sql
CREATE VIRTUAL TABLE IF NOT EXISTS vec_items USING vec0(
  item_id TEXT PRIMARY KEY,
  embedding FLOAT[512]
);
```
Follow 0002's header-comment convention (lines 1-16) documenting why dim is locked at 512 and that the vector is derived-only. The dim literal must match the `EMBED_DIM` Rust constant — note in the migration comment that they are coupled.

---

### `src-tauri/src/store/mod.rs` (MODIFY — register migration 0004)

**Analog:** itself — the existing migration block (lines 48-53 const declarations, lines 78-80 `execute_batch` calls).

**Add** (mirror exactly):
```rust
const MIGRATION_0004: &str = include_str!("migrations/0004_vec_backfill.sql");
// ...in init():
conn.execute_batch(MIGRATION_0004)?;
```
This is the one store-layer code edit; everything else in `store/` is read-only for Phase 1 except the vec-insert helper.

---

### `src-tauri/src/store/vec.rs` (MODIFY — add backfill insert helper)

**Analog:** `store/views.rs` typed query methods (`list_inbox_on`, lines 69-77) for the read side; the insert side is a parameterized `conn.execute` mirroring `oplog.rs::apply`. Add an `impl Store` method to insert `(item_id, embedding)` into `vec_items`. Keep the existing `register` fn untouched. The connection is `self.conn.lock()` (the `Mutex<Connection>` pattern, `store/mod.rs` lines 59-61). Parameterized SQL only (the V5 convention noted in `tickler.rs` line 39).

---

### `src-tauri/src/bin/eval.rs` (route, CLI subcommand)

**Analog:** `src-tauri/src/main.rs` (thin binary wrapper) + `lib.rs::run`. The eval/benchmark runner is operator-facing CLI, kept OUT of the Tauri command surface (RESEARCH structure note, line 233). Use `clap` (RESEARCH Standard Stack) — `std::time::Instant` for latency timing, not literal `criterion` (RESEARCH criterion note, lines 108 / A1). It calls `llm::eval`, replays each verb per `{model,backend,hardware}`, writes the report. **Planner flag (RESEARCH Open Question 2):** build for multiple hardware rows; with one machine, prove cross-hardware via report schema + one populated row (possible human-verify). Live runs (real model gate, actual backfill, benchmark) are human-verify steps mirroring the Phase 0 whisper precedent (RESEARCH planner note, line 506).

---

### `src-tauri/src/lib.rs` (MODIFY — wiring)

**Analog:** itself. Three additive edits:
1. `pub mod llm;` alongside `pub mod harness;` (line 11 region).
2. Spawn the availability probe timer in `setup()`, mirroring the tickler timer (lines 94-106).
3. Register any new Tauri command (e.g. an `availability_status` query the UI reads) in `invoke_handler![...]` (lines 132-142).

Keep `harness/` model-free — do NOT add any `llm::` call into the capture path or the existing timer.

---

### `src/components/.../ModelFreeIndicator.tsx` (component, event-driven)

**Analog:** `src/capture/VoiceButton.tsx` — a dumb shadcn surface using `invoke` + local state + an error/status string (lines 1-44). The indicator reads the availability flag and (later) listens for the `model-returned` event.

**Pattern to copy** (`VoiceButton.tsx` lines 1-3, 17-32):
```tsx
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";
// ...invoke a command, hold status in useState, render a shadcn primitive
```
**Hard constraint (CLAUDE.md global rule + RESEARCH anti-pattern):** reuse existing shadcn primitives ONLY — `src/components/ui/` has exactly `button`, `card`, `input`, `textarea`. Do NOT author a new component primitive. The indicator is a quiet, persistent, non-nagging status (D-15) — a small text/`Card` element using `text-muted-foreground` (the muted style already used in `VoiceButton.tsx` line 40 and `App.tsx` line 31). For the transition event, use `import { listen } from "@tauri-apps/api/event"` (sibling of the `@tauri-apps/api/core` import already in use).

---

### `src/App.tsx` (MODIFY — mount indicator)

**Analog:** itself — `useEffect`/`useState`/`invoke` setup (lines 1-25) and child-component mounting (lines 34-37). Mount `<ModelFreeIndicator />` in the `<header>` or main flow, mirroring how `<VoiceButton onCaptured={refresh} />` is mounted. Keep `App.tsx` dumb; all logic stays in Rust.

---

## Shared Patterns

### Trait + real-impl + test-mock (the boundary shape)
**Source:** `src-tauri/src/harness/voice.rs` (`Transcriber` trait lines 28-36, `MockTranscriber` per docstring lines 18-22, `WhisperTranscriber` real impl).
**Apply to:** `llm/backend.rs` (trait), `llm/openai_compat.rs` (real impl), `llm/stub.rs` (test mock).
This is the codebase's canonical "swappable boundary you can test offline" pattern and maps exactly onto `LlmBackend`.

### Layer-specific error enums via `thiserror`
**Source:** `store/mod.rs` `StoreError` (lines 39-45), `harness/capture.rs` `CaptureError` (lines 23-29), `harness/voice.rs` `VoiceError` (lines 39-47).
**Apply to:** every new `llm/` module — `LlmError` with `#[from]` variants. Reserve `anyhow::Result` for the CLI/eval boundary only.

### Stamped op-log writes for any derived data
**Source:** `store/oplog.rs` `Op::create_item` (lines 56-78), `tickler.rs::sweep` (lines 89-102).
**Apply to:** `llm/embed.rs` backfill (write derived vectors only) and any future derived write. Original captures are immutable (CAP-03); the LLM/backfill writes ONLY derived data (ARCHITECTURE component table — "router writes only derived items").

### Code-owned constant sets / single-source constants
**Source:** `harness/tickler.rs` `SOFT_TICKLER_KINDS` (line 28), `harness/capture.rs` `MAX_CAPTURE_LEN` (line 19).
**Apply to:** `EMBED_DIM = 512` (single source for migration DDL + embed assert, Pitfall 4) and the per-verb accuracy floor table.

### Deterministic, model-free, low-frequency guarded timer
**Source:** `lib.rs` `sweep_if_new_day` (lines 31-44) + tokio interval (lines 97-105).
**Apply to:** `llm/availability.rs` reachability probe — act only on transition, never on a tight poll (D-17).

### Validate untrusted input before it is trusted
**Source:** `harness/capture.rs::clamp` (lines 31-39) — validates untrusted capture before the store touch.
**Apply to:** `llm/openai_compat.rs` jsonschema backstop — validate untrusted model output before it is trusted (D-07; defense-in-depth after grammar decode).

### Tauri command seam (UI never touches logic directly)
**Source:** `commands/capture.rs` (`#[tauri::command]` thin wrapper delegating to harness, lines 14-22) + registration in `lib.rs` `invoke_handler!` (lines 132-142).
**Apply to:** any UI-readable availability query command. The eval/benchmark CLI is NOT a command — it is a separate `bin`/subcommand (operator-facing, RESEARCH line 233).

### Dumb shadcn frontend surface
**Source:** `src/capture/VoiceButton.tsx` (lines 1-44) — `invoke` + `useState` + existing shadcn `Button`, muted-foreground text.
**Apply to:** `ModelFreeIndicator.tsx`. Reuse `button`/`card`/`input`/`textarea` ONLY (CLAUDE.md). No new primitives.

### Versioned, inspectable, `include_str!`-embedded assets
**Source:** `store/mod.rs` migrations (lines 48-53) embedded via `include_str!`.
**Apply to:** `grammars/*.gbnf`, `grammars/*.schema.json`, and the gold-fixture JSONL — version-controlled, inspectable, portable (the sovereign/open-format ethos).

---

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `src-tauri/src/llm/eval/score.rs` | service | transform | Field-level value-accuracy scoring with semantic normalization (ISO-date equality, project-link resolution, enum match) has no precedent — Phase 0 is deterministic GTD with no model-output scoring. Use RESEARCH Pattern 3 (lines 299-307) directly. This is the genuinely novel, load-bearing piece of the phase (Pitfall 1). |
| `*.schema.json` grammar assets | config | — | No JSON-Schema asset exists in the codebase yet. Mirror the `include_str!`-versioned-asset *handling* from migrations, but the content/shape is new (Claude's discretion, D-06; mirror the GBNF per verb). |

> The two structured-decoding *mechanisms* (GBNF body field vs `response_format`) likewise have no codebase analog — they are external-API contract details. Use RESEARCH Pattern 2 (the never-both rule) as the source of truth.

## Metadata

**Analog search scope:** `src-tauri/src/{harness,store,commands}/`, `src-tauri/src/{lib,main}.rs`, `src-tauri/src/store/migrations/`, `src/components/ui/`, `src/capture/`, `src/App.tsx`.
**Files scanned:** ~20 Rust + 5 TS/TSX + 3 SQL.
**Strongest single analog:** `src-tauri/src/harness/voice.rs` — it already demonstrates trait + feature-gated real impl + test mock + off-critical-path discipline, which is the precise template for the entire `llm/` boundary.
**Pattern extraction date:** 2026-06-15
