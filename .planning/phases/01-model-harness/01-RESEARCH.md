# Phase 1: Model Harness - Research

**Researched:** 2026-06-15
**Domain:** On-device LLM harness behind an OpenAI-compatible `/v1` boundary (Rust/Tauri) — grammar-constrained structured decoding, on-device embeddings, value-accuracy eval gate, cross-hardware benchmarking, graceful degradation
**Confidence:** HIGH on the boundary/transport, structured-decoding mechanics, and degradation patterns; MEDIUM on the specific MLX-runtime constrained-decoding reliability (verified that it exists via Outlines, with documented regressions — see below); HIGH on eval-gate methodology.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Backend boundary & transport (MODEL-01)**
- **D-01:** Inference transport is **HTTP `/v1` via `async-openai`** — backend = URL + model name in config. In-process `llama-cpp-2` is a documented future option, **not** built this phase.
- **D-02:** **MLX is the default backend to target** on Apple Silicon (user's dev hardware) for both generation and embedding — behind the same `/v1` boundary. An MLX-backed `/v1` server (e.g. `mlx-lm` server, or LM Studio's MLX runtime) is the intended default once validated.
- **D-03:** **llama.cpp `llama-server` (Metal) is the grammar-constrained fallback** — used for any structured verb whose constrained decoding MLX cannot do reliably.
- **D-04:** **Ollama** remains a zero-config dev/benchmark swap option (same `/v1`), not the shipping default.
- **D-05:** **On-device only this phase.** Config can target only localhost/on-device backends; the consent + redaction path for remote use is **explicitly deferred**.

**Structured decoding (MODEL-03)**
- **D-06:** **GBNF grammar authored per structured verb** (parse, clarify/route) is the primary mechanism.
- **D-07:** A **`jsonschema` validation backstop** runs on every decoded output as defense-in-depth. **Pin a recent llama.cpp build** (bugs #11988/#11847); **do not set `grammar` + `json_schema` simultaneously.**

**Embedding (MODEL-06)**
- **D-08:** Embedding model is **EmbeddingGemma 308M (q4)**, generated on-device via `/v1/embeddings`.
- **D-09:** **Matryoshka dimension is locked at 512** — used consistently across the sqlite-vec index and query. Never change without re-embedding.
- **D-10:** Phase 1 ships the **embed verb + a one-shot backfill** into Phase 0's reserved sqlite-vec shape. **Live on-create embedding hooks and search querying are Phase 2.**

**Eval set & adoption gate (MODEL-04)**
- **D-11:** Held-out eval set covers **parse + clarify/route** verbs. (Embedding measured separately; day-shape synthesis out of scope.)
- **D-12:** Eval examples are **hand-authored gold fixtures** — curated, version-controlled JSONL of `input → expected structured output`.
- **D-13:** **"Value accuracy" = field-level correctness vs gold** (right `defer_until` date, right project link, right action/classification) with sensible normalization — **not** raw parse-rate.
- **D-14:** **Adoption gate = hard per-verb accuracy floor AND no-regression vs the current default.**

**Degradation UX (MODEL-05)**
- **D-15:** Model-absent state shown via a **quiet, persistent "running model-free" indicator** — no modal, no nagging.
- **D-16:** When the model is absent, model-dependent affordances hide (or show a soft "needs model" note) while capture/lists/tickler/journal remain fully usable. Phase 1 exposes the availability flag the UI reads.
- **D-17:** `availability.rs` exposes **reachability + a "model returned" transition event** (no polling). The standing exit check — "capture works with the model process killed" — must hold.

**Scope line & benchmark runner (MODEL-02)**
- **D-18:** **Done line = the harness, proven via eval/benchmark — no feature wiring.** parse/clarify/route are exercised by the eval harness, not the UI.
- **D-19:** The benchmark/eval runner is a **CLI subcommand** (criterion-style) emitting **both** a human-readable table **and** a portable JSON/JSONL report, recording per `{model, backend, hardware} × verb`: latency, parse-validity, value-accuracy.

### Claude's Discretion
- Concrete per-verb accuracy floor values (derive from measured baselines).
- Exact GBNF grammar contents per verb and JSON-Schema shapes for the backstop.
- Eval-set size and coverage breadth per verb (start small but trustworthy).
- Config file format/location for backend selection (URL + model name).
- Model warm-up / connection timeout / retry behavior behind the boundary.
- `llm/` internal file layout beyond architecture-prescribed `backend.rs` / `*_backend.rs` impls / `grammars/` / `availability.rs`.
- Time/place of the quiet model-free indicator in the UI (reuse existing shadcn components only).

### Deferred Ideas (OUT OF SCOPE)
- Wiring parse/clarify/route into the capture/clarify UI + auto-filing — Phase 2.
- Live on-create embedding hooks + semantic search querying — Phase 2 (Phase 1 only backfills).
- Day-shape synthesis verb and its eval coverage — Phase 3.
- Remote (off-device) inference + consent gate + redaction — deferred milestone (D-05).
- In-process `llama-cpp-2` embedded inference — documented future variant; HTTP `/v1` is the Phase 1 path (D-01).
- In-app benchmark GUI screen — CLI + report is the Phase 1 form (D-19).
- Backlog reprocessing of items captured while offline — Phase 1 emits the "model returned" event (D-17); the consumer is Phase 2.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| MODEL-01 | All parse/clarify/route/embed calls go through a single swappable backend behind an OpenAI-compatible boundary (config selects backend) | `async-openai` 0.41.0 `OpenAIConfig::with_api_base()` makes backend = URL + model name a runtime config; one `LlmBackend` trait with per-impl backend structs (Architecture Pattern 2) |
| MODEL-02 | Run the same parse/clarify/route tasks against different models on different hardware and compare (benchmark/eval runner) | CLI subcommand (criterion-style) reads the gold JSONL, replays each verb against each `{model,backend,hardware}`, emits table + JSON/JSONL report |
| MODEL-03 | Structured model outputs use grammar/JSON-schema-constrained decoding | llama.cpp `grammar` (GBNF) field + `response_format: json_schema`; LM Studio/MLX uses Outlines-backed `response_format`; `jsonschema` 0.x crate validation backstop |
| MODEL-04 | A held-out eval set measures value accuracy (not just parse rate) and gates adoption of any candidate model | Hand-authored gold-fixture JSONL; field-level normalized comparison; hard per-verb floor + no-regression-vs-incumbent gate |
| MODEL-05 | When no model is reachable, the app degrades gracefully to a plain GTD tool | `availability.rs` reachability probe + Tauri event emission on transition; UI reads an availability flag; quiet shadcn indicator |
| MODEL-06 | All generation and embedding run on-device by default; model of the user never leaves the device in readable form | localhost-only config (D-05); EmbeddingGemma 308M q4 via local `/v1/embeddings`; trivially satisfied because no remote path is built |
</phase_requirements>

## Summary

Phase 1 stands up the `llm/` module Phase 0 reserved: one `LlmBackend` trait, several HTTP backends behind an OpenAI-compatible `/v1` boundary, grammar/JSON-schema-constrained structured decoding for the parse/clarify/route verbs, an on-device embedding path that backfills Phase 0's reserved sqlite-vec shape, a value-accuracy eval gate over hand-authored gold fixtures, a cross-hardware benchmark CLI, and an availability layer that makes the app degrade to a plain GTD tool when no model is reachable. **No model output is wired into product features this phase (D-18)** — the verbs are exercised by the eval harness only.

The transport seam is `async-openai` 0.41.0: a `Client` built from `OpenAIConfig::with_api_base("http://localhost:PORT/v1")` makes "which backend" a pure config change (URL + model name), satisfying MODEL-01 by construction [VERIFIED: docs.rs/async-openai]. The two structured-decoding mechanisms diverge by backend: **llama.cpp `llama-server` (Metal)** accepts a non-standard `grammar` field (GBNF) and `response_format: {type: json_schema}` — the most mature path, and exactly D-03's fallback; **MLX runtimes** (LM Studio MLX, `mlx-lm` server) do constrained decoding via the **Outlines** library through `response_format`, which exists but has documented 2026 regressions on some MLX stacks [CITED: github.com/Blaizzy/mlx-vlm#1294]. This is the central risk and the reason D-03's fallback is load-bearing: **author GBNF for the structured verbs, run llama.cpp-Metal as the structured-decode backend if MLX constrained decoding does not pass the eval gate, and let MLX win where it does.** Because `async-openai` exposes a `byot` (bring-your-own-type) feature, the harness can add the non-standard `grammar` field for llama.cpp and keep standard `response_format` for MLX behind the same trait [VERIFIED: docs.rs/async-openai byot feature].

The eval gate is the gold of this phase. Pitfall 1 (verified, well-sourced) is that constrained decoding guarantees *shape*, not *value* — so the gate measures **field-level value accuracy** against hand-authored gold fixtures (right date, right project link, right classification), normalized, never raw parse rate. Adoption requires clearing a hard per-verb floor AND not regressing against the incumbent.

**Primary recommendation:** Build one `LlmBackend` trait + an `async-openai`-backed `OpenAiCompatBackend` parameterized by `{base_url, model, structured_mode}` where `structured_mode ∈ {Gbnf, JsonSchema, None}`; author per-verb GBNF + a mirrored JSON Schema; validate every decode with the `jsonschema` crate; ship a `kairostime-eval` CLI subcommand over a versioned gold JSONL; and gate `availability.rs` on a cheap reachability probe that emits a Tauri "model returned" event. Default-target MLX, fall back to llama.cpp-Metal for structured verbs, prove everything with the model process killed.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Backend selection (URL+model) | API/Backend (Rust harness `llm/`) | — | Config-selected `/v1` client; the WebView never knows which backend (Pattern 2) |
| Structured decoding (GBNF / json_schema) | API/Backend (`llm/` + the model server) | Database (none) | Grammar attaches at the request boundary; validation backstop in Rust before any store touch |
| Embedding generation | API/Backend (`llm/` embed verb → local `/v1/embeddings`) | Database/Storage (sqlite-vec write) | Embedding is a model call; the vector lands in the co-located sqlite-vec shape (Phase 0) |
| Embedding backfill (one-shot) | API/Backend (Rust harness reads items, embeds, writes vec) | Database/Storage | Reads `items`, writes derived vectors only — never mutates captures (DATA-01/CAP-03) |
| Eval/value-accuracy scoring | API/Backend (CLI subcommand, pure Rust) | — | Deterministic field comparison over gold JSONL; no model needed to *score*, only to *generate candidates* |
| Benchmark across hardware | API/Backend (CLI) | — | Operator-facing; replays verbs per `{model,backend,hardware}` |
| Availability / reachability | API/Backend (`availability.rs`) | Browser/Client (reads flag, renders indicator) | Reachability is a backend probe; the UI is a dumb consumer of the flag + event (D-16) |
| Model-free indicator UI | Browser/Client (existing shadcn) | — | Quiet persistent indicator; reuse shadcn primitives only (CLAUDE.md) |

## Standard Stack

### Core
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| `async-openai` | 0.41.0 | Typed Rust client for the OpenAI-compatible `/v1` boundary; `OpenAIConfig::with_api_base`; embeddings; `byot` for custom fields | The de-facto Rust client for `/v1`; one client, many local backends (llama.cpp/Ollama/MLX/LM Studio) → backend swap is config [VERIFIED: docs.rs/async-openai] |
| `jsonschema` | 0.x (latest; supports Draft 2020-12) | Validate every decoded structured output against the verb's schema (D-07 backstop) | High-performance Rust validator with Draft 2020-12 support; defense-in-depth after grammar decode [CITED: docs.rs/jsonschema] |
| `serde` / `serde_json` | 1.x (already in Cargo) | (De)serialize verb requests/responses, gold fixtures, eval reports | Already the project's serialization layer; gold JSONL + reports are serde-serialized |
| `criterion` | 0.8.2 | Benchmark-harness *style* for the cross-hardware runner (latency measurement) | The standard Rust benchmark crate [CITED: docs.rs/criterion]. **See note below — likely a CLI subcommand, not a literal `criterion` bench.** |

> **Criterion note:** D-19 says "criterion-style" and CLAUDE.md lists `criterion`. But `criterion` is built for *micro-benchmarks of in-process functions on the dev machine* — it does not naturally model "the same task across `{model,backend,hardware}` triples emitting a portable JSON/JSONL report with value-accuracy." The pragmatic reading: build the runner as a **plain `clap` CLI subcommand** that times each verb call (`std::time::Instant`), aggregates latency/parse-validity/value-accuracy per triple, and writes the report. Use `criterion` only if you additionally want statistically-rigorous latency distributions for a *fixed* backend on the *current* machine. **Recommend: CLI subcommand as the primary deliverable; `criterion` optional/secondary.** [ASSUMED — interpretation of D-19; flag for planner]

### Supporting
| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `clap` | 4.x | CLI argument parsing for the eval/benchmark subcommand (D-19) | The runner is operator-facing CLI; `clap` is the Rust standard. Verify version at install time. |
| `reqwest` | (transitive via `async-openai`) | HTTP transport | `async-openai` brings its own client; only add directly if you need a raw reachability `HEAD`/`GET` probe in `availability.rs` not covered by the typed client |
| `tokio` | 1.x (already in Cargo) | Async runtime for HTTP calls + the availability probe | Already present (`rt-multi-thread`, `macros`, `time`) |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| MLX runtime (default, D-02) | llama.cpp-Metal for everything | If MLX constrained decoding fails the eval gate, llama.cpp-Metal is the proven structured path. Slightly lower tok/s than MLX on Apple Silicon but mature GBNF. **This is exactly D-03.** |
| `async-openai` `grammar` via `byot` | Hand-rolled `reqwest` POST with a custom JSON body | `byot` keeps one typed client + adds the non-standard `grammar` field; hand-rolling duplicates the boundary. Use `byot`. |
| CLI subcommand runner | Literal `criterion` benches | criterion can't model cross-backend/hardware × value-accuracy reporting (see note). |
| `jsonschema` crate | Manual field-presence checks | The schema is the contract; a validator catches drift the grammar misses (e.g. enum values the grammar didn't constrain). Use the crate. |

**Installation (additions to `src-tauri/Cargo.toml`):**
```toml
async-openai = { version = "0.41", features = ["byot"] }   # byot adds *_byot methods for the non-standard `grammar` field
jsonschema = "0.x"   # verify exact version at install (pip index analog: `cargo search jsonschema`)
clap = { version = "4", features = ["derive"] }
# dev-dependencies:
criterion = "0.8"   # OPTIONAL — only if you want rigorous latency stats beyond the CLI runner
```

**Version verification (run before writing the plan):**
```bash
cargo search async-openai        # confirm 0.41.x is current
cargo search jsonschema          # confirm latest + Draft 2020-12 support
cargo search criterion           # confirm 0.8.x
cargo search clap                # confirm 4.x
```

## Package Legitimacy Audit

> slopcheck was not run in this session (sandboxed environment; `cargo`/registry confirmation pending at install time). All crates below are tagged per the provenance rule: discovered via official docs (`docs.rs`/`crates.io`) but **not** yet slopcheck-verified, so the planner should gate each new crate behind a `checkpoint:human-verify` (or a `cargo search`/`cargo add` confirmation) before install — consistent with the Phase 0 `whisper-rs` `[ASSUMED]` precedent.

| Package | Registry | Age (approx) | Source Repo | slopcheck | Disposition |
|---------|----------|--------------|-------------|-----------|-------------|
| `async-openai` | crates.io | mature, widely used | github.com/64bit/async-openai | not run | `[ASSUMED]` — verify `cargo add async-openai@0.41` before install |
| `jsonschema` | crates.io | mature | docs.rs/jsonschema | not run | `[ASSUMED]` — verify before install |
| `clap` | crates.io | mature (ubiquitous) | github.com/clap-rs/clap | not run | `[ASSUMED]` — verify before install (almost certainly fine) |
| `criterion` | crates.io | mature (ubiquitous) | github.com/bheisler/criterion.rs | not run | `[ASSUMED]` — optional; verify if used |

**Packages removed due to [SLOP]:** none.
**Packages flagged [SUS]:** none — all four are well-known ecosystem crates, but provenance rule still applies (verify at install).

*Note: `sqlite-vec`, `rusqlite`, `serde`, `tokio`, `chrono` are already in `Cargo.toml` from Phase 0 — no new audit needed.*

## Architecture Patterns

### System Architecture Diagram

```
                         ┌─────────────────────────────────────────────┐
   config (URL + model)  │  llm/ MODULE  (the ONE swappable boundary)    │
   ───────────────────►  │                                               │
                         │  ┌──────────────┐   selects    ┌───────────┐  │
   eval gold JSONL ────► │  │ LlmBackend    │◄────────────│  config   │  │
   (parse/clarify/route) │  │ trait         │             └───────────┘  │
                         │  │  parse()      │                            │
                         │  │  clarify_route() ─┐                        │
                         │  │  embed()      │   │ attaches per-verb       │
                         │  │  available()  │   │ GBNF (grammars/) or     │
                         │  └──────┬────────┘   │ json_schema             │
                         │         │            ▼                        │
                         │   ┌─────┴─────────────────────────┐           │
                         │   │ OpenAiCompatBackend            │           │
                         │   │  (async-openai Client)         │           │
                         │   │   structured_mode: Gbnf|       │           │
                         │   │     JsonSchema|None            │           │
                         │   └─────┬──────────────────────────┘           │
                         └─────────┼──────────────────────────────────────┘
                                   │  HTTP /v1/chat/completions
                                   │  HTTP /v1/embeddings
              ┌────────────────────┼─────────────────────┬──────────────┐
              ▼                    ▼                     ▼              ▼
       ┌────────────┐      ┌──────────────┐      ┌───────────┐  ┌──────────┐
       │ MLX server │      │ llama-server │      │  Ollama   │  │ (future  │
       │ (default,  │      │ (Metal,GBNF  │      │ (dev swap)│  │  remote, │
       │  Outlines) │      │  fallback)   │      │           │  │ deferred)│
       └────────────┘      └──────────────┘      └───────────┘  └──────────┘
              │ embed verb output (Vec<f32>, dim=512)
              ▼
       ┌────────────────────────────────────────────────────────┐
       │ STORE (Phase 0)  reads items → one-shot backfill →       │
       │  sqlite-vec co-located vec0 table (dim=512, D-09)        │
       │  writes ONLY derived vectors; never mutates captures     │
       └────────────────────────────────────────────────────────┘

   availability.rs ── reachability probe ──► Tauri event "model-returned"
                                              │ (no polling; transition only)
                                              ▼  read by WebView
                                     quiet shadcn "running model-free" indicator
```

The structured verbs (`parse`, `clarify_route`) are called **only by the eval/benchmark runner** this phase (D-18). The trait, the verbs, and the availability flag are the seams Phase 2/3 will consume — but no UI feature wires them yet.

### Recommended Project Structure
```
src-tauri/src/
├── llm/                          # NEW — the one swappable boundary (sibling of harness/)
│   ├── mod.rs                    # pub mod backend; verbs; availability; eval
│   ├── backend.rs                # LlmBackend trait + verb request/response types
│   ├── openai_compat.rs          # OpenAiCompatBackend (async-openai); structured_mode
│   ├── config.rs                 # BackendConfig: {base_url, model, structured_mode, timeouts}
│   ├── availability.rs           # reachability probe + "model returned" transition event (D-17)
│   ├── embed.rs                  # embed verb + one-shot sqlite-vec backfill (D-10)
│   ├── grammars/                 # per-verb GBNF + mirrored JSON Schema
│   │   ├── parse.gbnf
│   │   ├── parse.schema.json
│   │   ├── clarify_route.gbnf
│   │   └── clarify_route.schema.json
│   └── eval/
│       ├── mod.rs                # gate logic: per-verb floor + no-regression (D-14)
│       ├── fixtures.rs           # load gold JSONL (D-12)
│       ├── score.rs              # field-level value accuracy + normalization (D-13)
│       └── report.rs            # human table + portable JSON/JSONL (D-19)
├── eval/                         # gold fixtures (version-controlled, inspectable)
│   ├── parse.gold.jsonl
│   └── clarify_route.gold.jsonl
├── store/                        # Phase 0 — backfill writes the vec0 table here
└── harness/                      # Phase 0 — UNCHANGED this phase (no model in harness)
```
The CLI subcommand (D-19) lives behind a `bin` or a `cargo run -- eval ...` entry that calls `llm::eval`. Keep it out of the Tauri command surface — it is operator-facing, not a UI seam.

### Pattern 1: One `LlmBackend` trait, config-parameterized HTTP impl
**What:** A single trait exposing the typed verbs; one concrete `OpenAiCompatBackend` built from `BackendConfig`. Backend identity = `{base_url, model, structured_mode}`. Swapping MLX↔llama.cpp↔Ollama is a config change (MODEL-01).
**When to use:** Every model interaction this phase and forever (Architecture Pattern 2).
**Example:**
```rust
// Source: pattern from .planning/research/ARCHITECTURE.md Pattern 2 + async-openai docs
// [VERIFIED: docs.rs/async-openai — OpenAIConfig::with_api_base, Client::with_config]
pub enum StructuredMode { Gbnf, JsonSchema, None }

pub struct BackendConfig {
    pub base_url: String,   // e.g. "http://localhost:1234/v1" (LM Studio MLX) or 8080 (llama-server)
    pub model: String,      // e.g. "embeddinggemma-308m-q4" or a chat model id
    pub structured_mode: StructuredMode,
    pub timeout_secs: u64,
}

#[async_trait::async_trait]
pub trait LlmBackend: Send + Sync {
    async fn parse(&self, input: &str) -> anyhow::Result<ParseOut>;
    async fn clarify_route(&self, input: &str) -> anyhow::Result<RouteOut>;
    async fn embed(&self, text: &str) -> anyhow::Result<Vec<f32>>; // dim must == 512 (D-09)
    async fn available(&self) -> Availability;
}

pub struct OpenAiCompatBackend {
    cfg: BackendConfig,
    client: async_openai::Client<async_openai::config::OpenAIConfig>,
}
impl OpenAiCompatBackend {
    pub fn new(cfg: BackendConfig) -> Self {
        let oa = async_openai::config::OpenAIConfig::new()
            .with_api_base(&cfg.base_url)
            .with_api_key("local"); // any non-empty string for local servers
        Self { client: async_openai::Client::with_config(oa), cfg }
    }
}
```

### Pattern 2: Attaching structure per backend (GBNF vs json_schema) via `byot`
**What:** llama.cpp accepts a **non-standard** `grammar` field (raw GBNF string) on the chat-completions body; MLX/LM Studio use the **standard** `response_format: {type: "json_schema", json_schema: {...}}`. `async-openai`'s `byot` feature lets you send a custom body that includes `grammar` without forking the typed client.
**When to use:** Whenever `structured_mode != None`. Select the field by `structured_mode`, never set both (D-07; bugs #11988/#11847).
**Example:**
```rust
// [VERIFIED: docs.rs/async-openai byot feature — *_byot methods accept custom serde_json bodies]
// [CITED: lmstudio.ai/docs — GGUF uses llama.cpp grammar sampling; MLX uses Outlines via response_format]
fn build_body(cfg: &BackendConfig, messages: serde_json::Value, gbnf: &str, schema: &serde_json::Value) -> serde_json::Value {
    let mut body = serde_json::json!({ "model": cfg.model, "messages": messages });
    match cfg.structured_mode {
        StructuredMode::Gbnf       => { body["grammar"] = serde_json::json!(gbnf); }            // llama.cpp ONLY
        StructuredMode::JsonSchema => { body["response_format"] =                                // MLX / LM Studio / OpenAI-shape
            serde_json::json!({ "type": "json_schema", "json_schema": { "schema": schema } }); }
        StructuredMode::None       => {}
    }
    body // NEVER set both grammar + response_format (D-07; llama.cpp #11988/#11847)
}
```

### Pattern 3: Value-accuracy eval gate (the gold of the phase)
**What:** Score each verb's output **field-by-field against the gold fixture** with normalization (ISO-date equality not string equality; project-link resolution; classification enum match). Parse-validity is recorded but is NOT the gate. Gate = per-verb floor AND no-regression vs incumbent (D-13/D-14).
**When to use:** On every candidate-model adoption and in CI.
**Example:**
```rust
// [CITED: .planning/research/PITFALLS.md Pitfall 1 — "JSON validates 100%; verify VALUE accuracy"]
struct FieldScore { field: &'static str, correct: bool }
fn score_parse(out: &ParseOut, gold: &ParseGold, today: NaiveDate) -> Vec<FieldScore> {
    vec![
        FieldScore { field: "defer_until", correct: normalize_date(&out.defer_until, today) == gold.defer_until },
        FieldScore { field: "project_id",  correct: out.project_id == gold.project_id },
        FieldScore { field: "kind",        correct: out.kind == gold.kind },
    ]
}
// value_accuracy(verb) = correct_fields / total_fields over the held-out set
// adopt(model) = for each verb: accuracy >= FLOOR[verb] AND accuracy >= incumbent_accuracy[verb]
```

### Pattern 4: Availability with transition event (no polling)
**What:** `availability.rs` does a cheap reachability check (e.g. a short-timeout request to the backend's models/health endpoint). On a state transition unreachable→reachable it emits a Tauri event `model-returned`; on reachable→unreachable it updates a flag the UI reads. No busy polling on a hot path; capture never depends on it (D-17).
**When to use:** Backend startup + a low-frequency timer (mirror the Phase 0 `sweep_if_new_day` 1-per-interval pattern in `lib.rs`), and on-demand before a model call.
**Example:**
```rust
// [CITED: CONTEXT.md D-17; pattern mirrors lib.rs tickler timer (tokio::time::interval)]
pub enum Availability { Reachable, Unreachable }
// emit only on CHANGE:
if new == Availability::Reachable && last == Availability::Unreachable {
    app_handle.emit("model-returned", ())?;   // Phase 2 will trigger backlog reprocessing
}
```

### Anti-Patterns to Avoid
- **Setting `grammar` + `response_format: json_schema` together on llama.cpp** — known broken (#11988/#11847). Pick one per `structured_mode` (D-07).
- **Treating "valid JSON" as success** — Pitfall 1; the gate is *value* accuracy, not parse rate (D-13).
- **Any model call on the capture/critical path** — Anti-Pattern 5; `harness/` stays model-free. Capture must pass with the model process killed (CAP-04, D-17 exit check).
- **Polling the backend for availability on a tight loop** — use a transition event + low-frequency probe (D-17).
- **Hard-coding one runtime in the harness** — CLAUDE.md "What NOT to Use"; backend is config (URL+model).
- **Constraining the whole reasoning trace with GBNF** — Pitfall 1; constrain *structure only*, prefer reason-then-emit; keep schema permissive on free-text fields.
- **Authoring a new UI component for the indicator** — CLAUDE.md global rule; reuse existing shadcn (`Card`/`Button`/text only — `src/components/ui/` has `button`, `card`, `input`, `textarea`).

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| `/v1` HTTP client | A bespoke `reqwest` wrapper for chat/embeddings | `async-openai` 0.41 + `byot` for the `grammar` field | Typed requests/responses, streaming, embeddings, retries; `byot` covers the non-standard field |
| Grammar-constrained decoding | A token-masking sampler in Rust | The model server's native GBNF (llama.cpp) / Outlines (MLX) | Constrained decoding lives in the inference engine; the harness only attaches the grammar/schema |
| JSON Schema validation | Manual field-presence/enum checks | `jsonschema` crate | Draft 2020-12 validator catches drift the grammar misses; one source of truth |
| Latency benchmarking stats | Hand-rolled timing loops with manual variance math | `std::time::Instant` for the runner; `criterion` if rigorous stats wanted | Don't reinvent statistical benchmarking; but the *cross-backend report* is custom (criterion can't model it) |
| Vector storage | A new vector DB or file format | Phase 0's reserved sqlite-vec `vec0` shape (D-10) | Co-located, one-file, already chosen; backfill creates the `vec0` table at dim 512 |

**Key insight:** The harness's job is to *attach* structure (grammar/schema) and *validate* the result — the constrained decoding itself belongs to the inference engine behind the `/v1` boundary. Everything novel in this phase (the value-accuracy gate, the cross-hardware report, the availability transition event) is genuinely custom and worth building carefully; everything else is a thin shim over `async-openai`.

## Runtime State Inventory

> Phase 1 is additive (new `llm/` module); it is not a rename/refactor. One genuine runtime-state concern exists — the **reserved sqlite-vec shape** — because Phase 0 reserved it without creating the `vec0` table.

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | Phase 0 `store/vec.rs` **only registers the sqlite-vec extension** — it does NOT create a `vec0` virtual table, and no migration creates one (verified: `migrations/0001..0003` contain no `vec`/`embed`/`vector` DDL). Existing `.db` files have items but **no vector table yet**. | The D-10 backfill must (1) add a migration creating a `vec0` table with `dim=512` (D-09), (2) embed existing items, (3) write derived vectors. This is a **code edit (new migration) + a data backfill** — both are distinct tasks. |
| Live service config | The model backend (MLX/llama-server/Ollama) is an **external process** the user runs; its URL+model live in the new `config.rs` (not yet existing). No live service config carries an old name. | None — new config introduced this phase. |
| OS-registered state | None. No OS-registered model process this phase (HTTP `/v1`, user-launched). The Phase 0 capture hotkey is unaffected. | None — verified by inspecting `lib.rs` (only the global-shortcut + tickler timer are registered). |
| Secrets/env vars | `async-openai` reads `OPENAI_API_KEY`/`OPENAI_BASE_URL` from env by default, but local backends accept any non-empty key. Config should set base URL explicitly (not rely on env) for determinism. | Document: set `with_api_base` explicitly; a dummy api key is fine for localhost (D-05). No real secret. |
| Build artifacts | New `Cargo.toml` deps (`async-openai`, `jsonschema`, `clap`) change the lockfile/build. The `whisper` feature stays untouched. | `cargo build` after adding deps; no stale artifact carries an old name. |

**The canonical question — after every file is updated, what runtime systems still have stale state?** Only the `.db`: it has items but no vector table. The backfill creates the table and populates it; nothing else holds stale state.

## Common Pitfalls

### Pitfall 1: Grammar-constrained decoding guarantees shape, not value
**What goes wrong:** Output validates as JSON 100% of the time but the `defer_until` date is the wrong day, the classification is wrong, or the project link is missing. The clarify loop *looks* healthy while quietly mis-filing.
**Why it happens:** Token-masking pushes a small model out of distribution; teams treat "valid JSON" as "works."
**How to avoid:** The eval gate measures **field-level value accuracy with normalization**, not parse rate (D-13). Constrain *structure only*; keep schema permissive on reasoned fields; prefer reason-then-emit. Confirm grammar/control-token compatibility per model before adoption (some models e.g. Harmony-format break under GBNF).
**Warning signs:** 100% parse success but rising recategorize rate (a Phase 2 signal); valid-ISO-but-wrong-day-of-week dates; empty/garbled fields on a newly swapped model.
[CITED: PITFALLS.md Pitfall 1 — HIGH, arXiv 2502.14969 / 2501.10868]

### Pitfall 2: MLX constrained decoding is less mature than llama.cpp — the default backend may not pass the gate
**What goes wrong:** D-02 makes MLX the default, but MLX structured output (via Outlines) has documented 2026 regressions — e.g. `response_format=json_schema` running away to `max_tokens` producing invalid JSON, or `ParserTooComplex` HTTP 500s on some MLX stacks.
**Why it happens:** MLX's constrained-decoding path is newer; the Outlines integration and `enable_thinking` interactions have edge cases that llama.cpp's mature GBNF sampler does not.
**How to avoid:** This is precisely why D-03 exists. **Treat "does MLX constrained decoding pass the value-accuracy gate on Apple Silicon?" as an explicit spike task** (STATE.md already flagged a Phase-1 benchmark spike — this folds in). Run the eval gate against *both* MLX-via-`response_format` and llama.cpp-Metal-via-GBNF for the structured verbs. **Adopt MLX for structured verbs only if it clears the gate; otherwise route structured verbs to llama.cpp-Metal** while MLX may still serve embeddings/non-structured calls. Prefer LM Studio's MLX runtime (Outlines-backed, more stable surface) over raw `mlx_lm.server` if MLX is chosen.
**Warning signs:** Constrained generation that ignores `max_tokens`; HTTP 500 `ParserTooComplex`; invalid JSON from MLX where llama.cpp-Metal produces valid output on the same schema.
[CITED: github.com/Blaizzy/mlx-vlm#1294 (HTTP 500 ParserTooComplex / runaway generation); lmstudio.ai/docs (MLX uses Outlines) — MEDIUM-HIGH]

### Pitfall 3: llama.cpp `response_format` / `grammar` interaction bugs
**What goes wrong:** Setting both `grammar` and `response_format: json_schema` on the `/v1` endpoint, or relying on `json_schema` on an old build, produces flaky/garbled output.
**Why it happens:** Known 2025 llama.cpp bugs (#11988, #11847) on the `/v1` endpoint.
**How to avoid:** Pin a recent `llama-server` build; set exactly one of `grammar` / `response_format` per request (driven by `structured_mode`); validate with the `jsonschema` crate as a backstop (D-07).
**Warning signs:** Empty fields, garbled output, or schema-violating output that the grammar should have prevented.
[CITED: CLAUDE.md version-compat notes + PITFALLS.md — HIGH (official issue tracker)]

### Pitfall 4: Embedding dimension drift breaks the vector store silently
**What goes wrong:** EmbeddingGemma's Matryoshka output is sliced to a dim; if the backfill writes 768 (or 256) while the `vec0` table is declared 512, the index is wrong and any future search is corrupt — and re-embedding the whole corpus is the only fix.
**Why it happens:** The embedding endpoint may return full-dim vectors; the truncation-to-512 must be explicit and consistent (D-09).
**How to avoid:** Lock dim=512 in **one constant** used by both the `vec0` DDL and the embed verb; assert `embedding.len() == 512` before any write; version embeddings by model id so a future model swap triggers a controlled re-embed, not silent corruption.
**Warning signs:** `vec0` insert errors on dimension mismatch; or (worse) no error but garbage similarity if truncation is inconsistent.
[CITED: CLAUDE.md (Matryoshka 512 consistency) + PITFALLS.md performance trap "vector store full re-embed on model change" — MEDIUM-HIGH]

### Pitfall 5: A model call leaks onto the capture / critical path
**What goes wrong:** Adding `llm/` tempts wiring an enrichment call into capture or a hot path; the moment the model is slow/absent the core loop breaks.
**Why it happens:** "It's right there" convenience.
**How to avoid:** `harness/` stays model-free (Anti-Pattern 5). The standing exit check (D-17): capture works with the model process killed — keep/extend a test mirroring Phase 0's `offline_with_process_killed`. No model call in any synchronous UI path this phase (and capture has no model call ever).
**Warning signs:** Capture latency tracking model latency; any `llm::` import inside `harness/capture.rs`.
[CITED: PITFALLS.md Pitfall 8 / Anti-Pattern 5; CAP-04 + Phase 0 test precedent — HIGH]

### Pitfall 6: Cross-hardware inference UX assumed from the dev machine only
**What goes wrong:** The benchmark is run only on the strong M-series dev box; a weaker target OOMs or drops to single-digit tok/s with the parse model + embedding model + vector store + OS all resident.
**Why it happens:** Unified-memory Apple Silicon hides the VRAM-copy bottleneck; developers test their own floor.
**How to avoid:** The runner records peak memory and time-to-first-token, not just latency; the report is per `{model,backend,hardware}` so weaker targets are first-class rows (D-19). Size to the *sum* of resident models. (Actual weak-hardware runs may be a human-verify step if no second machine is available — flag for the planner.)
**Warning signs:** No memory column in the report; benchmark rows only ever for one hardware id.
[CITED: PITFALLS.md Pitfall 8 — MEDIUM]

## Code Examples

### Pointing the boundary at a local backend (config = URL + model)
```rust
// [VERIFIED: docs.rs/async-openai 0.41 — OpenAIConfig::with_api_base + Client::with_config]
// MLX (LM Studio) default:   base_url "http://localhost:1234/v1"
// llama-server fallback:     base_url "http://localhost:8080/v1"
// Ollama dev swap:           base_url "http://localhost:11434/v1"
let cfg = BackendConfig {
    base_url: "http://localhost:1234/v1".into(),
    model: "qwen2.5-7b-instruct-mlx".into(),
    structured_mode: StructuredMode::JsonSchema, // MLX path
    timeout_secs: 30,
};
let backend = OpenAiCompatBackend::new(cfg);
```

### On-device embedding via `/v1/embeddings` (dim locked at 512)
```rust
// [VERIFIED: docs.rs/async-openai — Embeddings API]; [CITED: CLAUDE.md EmbeddingGemma 512]
pub const EMBED_DIM: usize = 512; // D-09 — single source of truth for DDL + verb
async fn embed(&self, text: &str) -> anyhow::Result<Vec<f32>> {
    let req = async_openai::types::CreateEmbeddingRequestArgs::default()
        .model(&self.cfg.model)        // e.g. "embeddinggemma-308m-q4"
        .input(text)
        .dimensions(EMBED_DIM as u32)  // Matryoshka slice to 512 (if server honors it)
        .build()?;
    let resp = self.client.embeddings().create(req).await?;
    let v: Vec<f32> = resp.data[0].embedding.clone();
    anyhow::ensure!(v.len() == EMBED_DIM, "embedding dim {} != {}", v.len(), EMBED_DIM); // Pitfall 4
    Ok(v)
}
```
> If a given server does not honor the `dimensions` param, truncate the returned vector to `EMBED_DIM` explicitly and (per Matryoshka) optionally L2-renormalize — keep this consistent between index and query forever.

### Creating the reserved vec0 table for the backfill (new migration)
```sql
-- [CITED: store/vec.rs comment "shape reserved, no vec0 query in Phase 0" — table created HERE in Phase 1]
-- migrations/0004_vec_backfill.sql  (dim MUST equal EMBED_DIM=512, D-09)
CREATE VIRTUAL TABLE IF NOT EXISTS vec_items USING vec0(
  item_id TEXT PRIMARY KEY,
  embedding FLOAT[512]
);
-- backfill is a Rust loop: read items, embed(text), insert (item_id, embedding) — derived data only
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| Prompt-only "please return JSON" | Grammar/JSON-schema constrained decoding at sampling time | mature 2024→2026 | Structural validity by construction; but value accuracy still must be measured (Pitfall 1) |
| llama.cpp the only mature GBNF path | MLX adds constrained decoding via Outlines (LM Studio 0.3.4+) | LM Studio shipped MLX 2024; constrained output via Outlines since | MLX viable as default *if* it passes the gate; llama.cpp-Metal remains the reliable fallback (D-03) |
| Parse-rate as the success metric | Field-level value accuracy on held-out gold | current best practice | The adoption gate that actually protects the clarify loop (D-13/D-14) |
| `async-openai` standard types only | `byot` feature for custom request/response fields | recent | Lets one typed client carry the non-standard llama.cpp `grammar` field |

**Deprecated/outdated:**
- Setting both `grammar` and `response_format` on llama.cpp `/v1` — broken (#11988/#11847); never do it.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | The benchmark runner is best built as a `clap` CLI subcommand (with `std::time::Instant` timing) rather than literal `criterion` benches; `criterion` is optional | Standard Stack (criterion note) | Low — if `criterion`-literal is required, add it; the CLI is still needed for the cross-backend report |
| A2 | MLX constrained decoding (Outlines) may NOT pass the value-accuracy gate on some models/stacks, forcing structured verbs onto llama.cpp-Metal | Pitfall 2 | Medium — drives the spike; if MLX is solid, llama.cpp fallback is just unused infra (cheap) |
| A3 | The `dimensions` param is honored by the chosen embedding server; if not, explicit truncation to 512 is required | Code Examples / Pitfall 4 | Medium — wrong dim silently corrupts the future vector index; mitigated by the `ensure!(len==512)` assert |
| A4 | Exact crate versions: `async-openai` 0.41.0, `jsonschema` latest (Draft 2020-12), `criterion` 0.8.2, `clap` 4.x — to be `cargo search`-confirmed at install (no slopcheck this session) | Package Legitimacy Audit | Low — all are well-known crates; provenance rule says verify before install |
| A5 | LM Studio's MLX runtime (Outlines-backed) is a more stable structured-output surface than raw `mlx_lm.server` | Pitfall 2 | Low — either MLX server works behind the same `/v1` boundary; pick whichever passes the gate |
| A6 | `async-openai` `OpenAIConfig::with_api_base` works against localhost OpenAI-compatible servers (confirmed pattern for Ollama/LM Studio) | Pattern 1 / Code Examples | Low — verified via docs + community usage |

## Open Questions (RESOLVED)

1. **Does the user's chosen MLX server expose `/v1/embeddings`, or is embedding a separate model/server?**
   - What we know: MLX chat servers expose `/v1/chat/completions`; embedding support varies by server. EmbeddingGemma is the chosen embedding model (D-08).
   - What's unclear: Whether the *same* MLX server serves both chat and EmbeddingGemma embeddings, or whether the embed verb points at a *different* base_url (still localhost, still `/v1/embeddings`).
   - Recommendation: Make `embed` use its **own `BackendConfig`** (separate base_url/model) — generation and embedding are independent backends behind the same boundary. The config format (Claude's discretion) should allow two backend entries.
   - **RESOLVED (Plan 01-01 Task 2):** `embed` gets its own `BackendConfig` inside `LlmConfig` (separate base_url + model). Generation and embedding are independent backend entries behind the same `/v1` boundary, so the same MLX server is *not* assumed to serve both — config selects each independently.

2. **Is a second (weaker) machine available for the cross-hardware benchmark, or is cross-hardware proven by report-schema + one run?**
   - What we know: D-19 requires the report to record `{model,backend,hardware}`; the user's dev box is Apple Silicon.
   - What's unclear: Whether a non-Apple/weaker target exists this phase.
   - Recommendation: Build the runner to *support* multiple hardware rows; if only one machine exists, the cross-hardware capability is proven by the report schema + a single populated row, with a note that additional rows are added when hardware is available. Flag as a possible human-verify.
   - **RESOLVED (Plan 01-04 Task 3 + Plan 01-06 Task 3):** The runner supports multiple `{model,backend,hardware}` rows; a single populated row plus the portable report schema proves the cross-hardware *capability*. Additional rows on other hardware are added as a human-verify step (Plan 01-06) when a second machine is available — not a code change.

3. **Concrete per-verb accuracy floor values (D-14, Claude's discretion).**
   - What we know: The floor must be set from measured baselines, not guessed.
   - What's unclear: No baseline exists until the first model is run against the gold set.
   - Recommendation: Plan a task that (a) authors the gold set, (b) runs the incumbent/first model to establish a baseline, (c) sets the floor at/just-below that baseline so it is meaningful but achievable. The *incumbent* for "no-regression" is whatever model is configured as default when the gate first runs.
   - **RESOLVED (Plan 01-04 Task 2 → Plan 01-06 Task 2):** The floor table ships in `eval/mod.rs` as a code constant with placeholders explicitly marked "set from measured baseline in Plan 06". Plan 01-06 runs the incumbent against the gold set, records `eval-baseline.json`, and transcribes per-verb floors at/just-below the measured baseline. Floors are derived, never guessed.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust + cargo | Build the harness | ✓ (Phase 0 builds) | 1.83+ (rust-version pinned) | — |
| An MLX `/v1` server (LM Studio MLX or `mlx-lm`) | D-02 default backend; benchmark | ✗ (user must install) | — | llama.cpp-Metal (D-03) for structured; required for the live benchmark |
| llama.cpp `llama-server` (Metal, recent build) | D-03 structured fallback; benchmark | ✗ (user must install) | recent build (post #11988/#11847 fixes) | none for the structured-decode gate — at least one constrained-capable server is required to *run* the gate |
| EmbeddingGemma 308M q4 GGUF/MLX weights | D-08 embed verb + backfill | ✗ (huggingface-cli pull) | 308M q4 | none — required for the embedding backfill |
| Ollama | D-04 dev/benchmark swap | ✗ (optional) | — | not required; convenience |

**Missing dependencies with no fallback (block the *live* eval/backfill, not the *build*):**
- At least one constrained-decoding-capable `/v1` server (MLX or llama.cpp-Metal) must be running to execute the value-accuracy gate and the benchmark.
- EmbeddingGemma weights + an embeddings-capable `/v1` server to run the backfill.

**Missing dependencies with fallback:**
- MLX vs llama.cpp-Metal: each is a fallback for the other behind the same boundary (D-02/D-03).
- Ollama: optional convenience only.

> **Planner note:** The *code* (trait, backends, grammars, eval scorer, report writer, availability, backfill logic, CLI) can all be built and unit-tested with **mocked/stub backends** and a tiny fixture — no live model needed for most tasks. The tasks that need a live server (running the gate against a real model, the actual embedding backfill, the cross-hardware benchmark) should be grouped and may be **human-verify** steps, mirroring the Phase 0 whisper/voice live-verify precedent in STATE.md.

## Validation Architecture

> nyquist_validation is enabled (config.json `workflow.nyquist_validation: true`).

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in `#[test]` / `cargo test` (Phase 0 precedent — named test modules matched by VALIDATION filter strings) |
| Config file | none — Cargo's built-in test harness; `[lib] doctest = false` already set |
| Quick run command | `cargo test --lib llm::` |
| Full suite command | `cargo test` (all Phase 0 + Phase 1 tests, default features, model-free) |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| MODEL-01 | Backend = config (URL+model); swapping is config-only | unit | `cargo test --lib llm::config::backend_is_config_selected` | ❌ Wave 0 |
| MODEL-03 | Exactly one of `grammar`/`response_format` set per `structured_mode`; never both | unit | `cargo test --lib llm::openai_compat::structured_mode_sets_one_field` | ❌ Wave 0 |
| MODEL-03 | `jsonschema` backstop rejects schema-violating output | unit | `cargo test --lib llm::eval::schema_backstop_rejects_invalid` | ❌ Wave 0 |
| MODEL-04 | Value accuracy scored field-level with normalization (not parse rate) | unit | `cargo test --lib llm::eval::value_accuracy_field_level` | ❌ Wave 0 |
| MODEL-04 | Adoption gate = per-verb floor AND no-regression | unit | `cargo test --lib llm::eval::gate_floor_and_no_regression` | ❌ Wave 0 |
| MODEL-06 | embed verb asserts dim == 512; backfill writes derived vectors only | unit | `cargo test --lib llm::embed::embed_dim_is_512` / `backfill_writes_only_derived` | ❌ Wave 0 |
| MODEL-05 | availability transition emits "model-returned" only on change | unit | `cargo test --lib llm::availability::emits_on_transition_only` | ❌ Wave 0 |
| MODEL-05 / CAP-04 | capture works with model process killed (standing exit check, D-17) | unit | `cargo test --lib capture::offline_with_process_killed` | ✅ (extend Phase 0 test to assert no `llm` dependency) |
| MODEL-02 | benchmark runner emits table + portable JSON/JSONL per `{model,backend,hardware}×verb` | unit (report serialization) + manual (live run) | `cargo test --lib llm::eval::report_round_trips_json` + manual CLI run | ❌ Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test --lib llm::` (fast, model-free; stub backends)
- **Per wave merge:** `cargo test` (full suite incl. Phase 0 regression)
- **Phase gate:** Full suite green + the live eval gate run against the default model (human-verify if no live server in CI) before `/gsd-verify-work`

### Wave 0 Gaps
- [ ] `llm/eval/score.rs` tests — value-accuracy field comparison + normalization (covers MODEL-04)
- [ ] `llm/eval/mod.rs` tests — gate logic floor + no-regression (covers MODEL-04)
- [ ] `llm/openai_compat.rs` tests — structured_mode field selection; a **stub/mock backend** so verbs are testable without a live model
- [ ] `llm/embed.rs` tests — dim==512 assert; backfill writes derived-only (no capture mutation)
- [ ] `llm/availability.rs` tests — transition-only event emission
- [ ] `eval/parse.gold.jsonl` + `eval/clarify_route.gold.jsonl` — small but trustworthy gold fixtures (test data)
- [ ] Extend `capture::offline_with_process_killed` to assert the capture path imports nothing from `llm::`
- [ ] A mock/stub `LlmBackend` impl (test-only) so the gate/runner are CI-testable without a model

## Sources

### Primary (HIGH confidence)
- `docs.rs/async-openai` (0.41.0) — `OpenAIConfig::with_api_base`, `Client::with_config`, Embeddings API, `byot` feature for custom request/response types
- `crates.io/crates/criterion` (0.8.2), `docs.rs/jsonschema` (Draft 2020-12) — version + capability confirmation
- `lmstudio.ai/docs/developer/openai-compat/structured-output` — GGUF uses llama.cpp grammar sampling; MLX uses the Outlines library; both via `response_format`; sub-7B models often can't do structured output
- `.planning/research/ARCHITECTURE.md` — Pattern 1 (deterministic harness), Pattern 2 (one `LlmBackend` trait + `available()`), prescribed `src-tauri/src/llm/` layout
- `.planning/research/PITFALLS.md` — Pitfall 1 (value vs shape), Pitfall 8 (cross-hardware), Anti-Pattern 5 (capture model-free), llama.cpp #11988/#11847
- Codebase: `src-tauri/src/store/vec.rs` (extension registered, NO vec0 table yet), `Cargo.toml` (current deps), `lib.rs`/`harness/` (module + timer patterns), `store/item.rs`/`migrations/` (no vector DDL)
- `CLAUDE.md` — stack table, version-compat notes, "What NOT to Use", reuse-existing-shadcn rule

### Secondary (MEDIUM confidence)
- WebSearch (verified against LM Studio docs) — MLX OpenAI-compatible servers (`mlx-lm`, mlx-textgen, mlx-openai-server) supporting `response_format`/guided decoding via Outlines/lm-format-enforcer
- WebSearch — async-openai + Ollama/LM Studio localhost base-URL usage pattern (`OPENAI_BASE_URL` / `with_api_base`)

### Tertiary (LOW confidence — flagged for validation)
- `github.com/Blaizzy/mlx-vlm#1294` — MLX `response_format=json_schema` regressions (HTTP 500 ParserTooComplex / runaway generation). This is an mlx-*vlm* issue; the mlx-*lm* text path may differ — **the Phase 1 spike must confirm MLX text constrained-decoding reliability directly** (this is exactly why D-03 exists).

## Metadata

**Confidence breakdown:**
- Standard stack / boundary (`async-openai`, config-selected backend): HIGH — verified via docs.rs; mechanism (`with_api_base` + `byot`) directly satisfies MODEL-01.
- Structured decoding mechanics (GBNF / json_schema / never-both): HIGH — official docs + known-bug references.
- MLX constrained-decoding reliability as the default: MEDIUM — exists via Outlines, documented regressions; resolved by the explicit spike + the llama.cpp-Metal fallback (D-03).
- Eval gate methodology (value accuracy, floor + no-regression): HIGH — directly from PITFALLS Pitfall 1 + CONTEXT decisions.
- Embedding path / dim-512 / backfill into reserved sqlite-vec: HIGH on the storage shape (verified vec0 table not yet created), MEDIUM on whether the chosen server honors the `dimensions` param (mitigated by explicit truncation + assert).
- Availability / degradation: HIGH — clear pattern, mirrors Phase 0 timer; the capture-killed exit check already has a Phase 0 test to extend.

**Research date:** 2026-06-15
**Valid until:** 2026-07-15 for the stack/patterns; ~2 weeks for the MLX constrained-decoding specifics (fast-moving — re-verify the spike findings at plan time).
