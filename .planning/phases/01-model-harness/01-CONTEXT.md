# Phase 1: Model Harness - Context

**Gathered:** 2026-06-15
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 1 stands up **the one swappable LLM boundary** — the `llm/` module the Phase 0
architecture reserved — and proves it works, without wiring any model output into product
features. It delivers:

- A single **config-selected backend behind an OpenAI-compatible `/v1` boundary** (`LlmBackend`
  trait + impls), interchangeable by configuration alone.
- **Grammar-constrained structured decoding** (GBNF per verb) for the parse/clarify/route verbs,
  with a JSON-Schema validation backstop.
- An **on-device embedding path**: an embed verb plus a one-shot backfill into Phase 0's reserved
  sqlite-vec shape.
- A **held-out eval set** that measures *value accuracy* (not just parse rate) and **gates
  adoption** of any candidate model.
- A **cross-hardware benchmark/eval runner** (CLI) that compares `{model, backend, hardware}` and
  emits a portable report.
- **Graceful degradation**: an availability layer so that when no model is reachable the app
  degrades to a fully-usable plain GTD tool.

**Not in this phase:** wiring parse/clarify/route into the capture/clarify UI and auto-filing
(Phase 2); semantic *search* querying and live on-create embedding hooks (Phase 2); the morning
surface / day-shape synthesis verb (Phase 3); the learning/dossier synthesis (Phase 4/5); remote
(off-device) inference + the consent/redaction path (deferred milestone); multi-device sync / real
CRDT engine (deferred milestone).

</domain>

<decisions>
## Implementation Decisions

### Backend boundary & transport (MODEL-01)
- **D-01:** Inference transport is **HTTP `/v1` via `async-openai`** — backend = URL + model name
  in config. This is the constant seam that makes model/hardware experiments a config change.
  In-process `llama-cpp-2` is a documented future option, **not** built this phase.
- **D-02:** **MLX is the default backend to target** on Apple Silicon (the user's dev hardware) for
  both generation and embedding — the Apple-native fast path, behind the same `/v1` boundary
  (no harness change). An MLX-backed `/v1` server (e.g. `mlx-lm` server, or LM Studio's MLX
  runtime) is the intended default once validated.
- **D-03:** **llama.cpp `llama-server` (Metal) is the grammar-constrained fallback** — used for any
  structured verb whose constrained-decoding MLX cannot do reliably. llama.cpp's GBNF support is
  the most mature, so the fallback path is exactly where GBNF shines.
- **D-04:** **Ollama** remains a zero-config dev/benchmark swap option (same `/v1`), not the
  shipping default.
- **D-05:** **On-device only this phase.** Config can target only localhost/on-device backends;
  the consent + redaction path required for any remote use is **explicitly deferred** (spec §7 +
  CLAUDE.md). This makes the "model of the user never leaves the device in readable form"
  invariant (MODEL-06) trivially true.

### Structured decoding (MODEL-03)
- **D-06:** **GBNF grammar authored per structured verb** (parse, clarify/route) is the primary
  mechanism — the spec's named approach and the most reliable on llama.cpp.
- **D-07:** A **`jsonschema` validation backstop** runs on every decoded output as
  defense-in-depth before anything is trusted. **Pin a recent llama.cpp build** (known 2025
  `response_format`/`json_schema` bugs #11988/#11847); do not set `grammar` + `json_schema`
  simultaneously.

### Embedding (MODEL-06)
- **D-08:** Embedding model is **EmbeddingGemma 308M (q4)**, generated on-device via
  `/v1/embeddings`.
- **D-09:** **Matryoshka dimension is locked at 512** — used consistently across both the
  sqlite-vec index and query. (Must never change without re-embedding; 512 chosen over 256 for
  retrieval fidelity headroom, over 768 to bound index size.)
- **D-10:** Phase 1 ships the **embed verb + a one-shot backfill** that generates embeddings for
  existing items and writes them into Phase 0's reserved sqlite-vec shape — proving the on-device
  embedding storage path end-to-end. **Live on-create embedding hooks and search querying are
  Phase 2.**

### Eval set & adoption gate (MODEL-04) — the gold of this phase
- **D-11:** The held-out eval set covers **parse + clarify/route** verbs. (Embedding quality is
  measured separately via retrieval, not in this set; day-shape synthesis is out of scope until
  Phase 3.)
- **D-12:** Eval examples are **hand-authored gold fixtures** — a curated, version-controlled
  JSONL of `input → expected structured output`. Inspectable, portable, deterministic, model-free
  to maintain (fits the sovereign/open-format ethos). There is no real user corpus yet, so this is
  the only honest source.
- **D-13:** **"Value accuracy" = field-level correctness vs gold** (right `defer_until` date, right
  project link, right action/classification) with sensible normalization — **not** raw parse-rate
  / "valid JSON". Automatable in the runner and in CI.
- **D-14:** **Adoption gate = hard per-verb accuracy floor AND no-regression vs the current
  default.** A candidate model is adopted only if it clears the floor *and* does not regress
  against the incumbent. Concrete floor values are set from measured baselines (research /
  Claude's discretion).

### Degradation UX (MODEL-05)
- **D-15:** Model-absent state is shown via a **quiet, persistent "running model-free"
  indicator** — no modal, no nagging (consistent with Phase 0's gentle ethos). The user always
  knows why AI affordances are absent.
- **D-16:** When the model is absent, **model-dependent affordances hide** (or show a soft
  "needs model" note) while **capture, lists, tickler, and journal remain fully usable**. Degrade,
  never break. (Per-feature hide-vs-disable nuance is left to the consuming phase; Phase 1 exposes
  the availability flag the UI reads.)
- **D-17:** `availability.rs` exposes **reachability + transition events** — it reports current
  reachability *and* emits a "model returned" event so later phases can trigger backlog
  reprocessing of items captured while offline, without polling. The standing exit check —
  "capture works with the model process killed" — must hold.
- **D-20 (shadcn rule interpretation, user-confirmed 2026-06-15):** The CLAUDE.md global rule
  *"always use existing shadcn components for UI components, do not create any new components"*
  prohibits authoring **new shadcn primitive components under `src/components/ui/`** — it does
  **not** prohibit a thin **feature component** that *composes* existing primitives. The Phase 1
  model-free indicator is therefore implemented as a feature component
  (`src/components/ModelFreeIndicator.tsx`, mirroring the existing `VoiceButton.tsx` pattern) that
  reuses existing shadcn primitives only. No new `src/components/ui/` primitive may be created.

### Scope line & benchmark runner (MODEL-02)
- **D-18:** **Done line = the harness, proven via eval/benchmark — no feature wiring.**
  parse/clarify/route are exercised by the eval harness, not the UI; they get wired into product
  in Phase 2 (clarify/auto-file) and Phase 3 (surface). This keeps Phase 1 a clean phase-gate.
- **D-19:** The benchmark/eval runner is a **CLI subcommand** (criterion-style) that emits **both**
  a human-readable comparison table **and** a portable JSON/JSONL report, recording per
  `{model, backend, hardware} × verb`: latency, parse-validity, and value-accuracy. Inspectable
  and version-controllable.

### Claude's Discretion
- Concrete per-verb accuracy floor values (derive from measured baselines).
- Exact GBNF grammar contents per verb and the JSON-Schema shapes for the backstop.
- Eval-set size and coverage breadth per verb (start small but trustworthy).
- Config file format/location for backend selection (URL + model name).
- Model warm-up / connection timeout / retry behavior behind the boundary.
- `llm/` internal file layout beyond the architecture-prescribed
  `backend.rs` / `*_backend.rs` impls / `grammars/` / `availability.rs`.
- Time/place of the quiet model-free indicator in the UI (reuse existing shadcn components only).

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Requirements & roadmap
- `.planning/REQUIREMENTS.md` — Phase 1 requirements MODEL-01..06 (full text + Out of Scope table)
- `.planning/ROADMAP.md` §"Phase 1: Model Harness" — goal + 4 success criteria + `Depends on: Phase 0`
- `.planning/PROJECT.md` — core value, constraints (privacy/on-device, model-agnostic+hardware-aware, graceful-degradation), anti-pattern guardrails, Key Decisions table

### Architecture (the load-bearing patterns for this phase)
- `.planning/research/ARCHITECTURE.md` — esp. **Pattern 1** (deterministic harness calls the LLM at named decision points — model never drives the loop), **Pattern 2** (one swappable `LlmBackend` trait with grammar-constrained output; `available()` drives graceful degradation), and the prescribed `src-tauri/src/llm/` layout (`backend.rs` trait, `llama_cpp.rs`, `ollama.rs`, `grammars/`, `availability.rs`) — extend this layout to add the MLX backend
- `.planning/research/PITFALLS.md` — esp. the llama.cpp `response_format`/`json_schema` bug workarounds, grammar-constrained-decoding reliability, and the "offline-always verified with the model killed" check

### Stack specifics
- `CLAUDE.md` (project) — full Technology Stack table & version-compatibility notes (Tauri 2.10; `async-openai`; `llama-server` grammar gotchas #11988/#11847; EmbeddingGemma 308M + Matryoshka; sqlite-vec; the optional **MLX Apple-Silicon backend behind the same `/v1` boundary**; in-process `llama-cpp-2` as the embedded variant); "What NOT to Use" guardrails (no cloud LLM as default; no prompt-only JSON; no hard-coded model/runtime); global rule to reuse existing shadcn components
- `.planning/research/STACK.md` — stack rationale and alternatives considered
- `.planning/research/SUMMARY.md` / `.planning/research/FEATURES.md` — project research overview

### Phase 0 foundation (what Phase 1 builds on)
- `.planning/phases/00-deterministic-foundation/00-CONTEXT.md` — locked stack (D-01 Rust+Tauri+SQLite), `harness/` vs `llm/` separation, sqlite-vec co-located shape (D-03), capture-must-be-model-free invariant
- `src-tauri/src/store/` — item model, op-log → materialized-view discipline, `vec.rs` (reserved sqlite-vec shape to backfill), migrations
- `src-tauri/src/harness/` — existing deterministic harness modules (capture/journal/tickler/voice); Phase 1 adds the sibling `llm/` module

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- `src-tauri/src/store/vec.rs` + migrations — Phase 0 reserved the sqlite-vec shape co-located in
  the same `.db` file; D-10's one-shot backfill writes embeddings here (dim must = 512 per D-09).
- `src-tauri/src/store/` (item model, op-log, views) — the harness reads items here to build eval
  fixtures and to backfill embeddings; the LLM writes only *derived* data, never mutating captures.
- `src-tauri/src/harness/*` — pattern for a deterministic module exposing Tauri commands; the new
  `llm/` module mirrors this structure (trait + impls + commands).
- Existing shadcn components under `src/components/ui/` — reuse for the quiet model-free indicator
  (D-15); **do not author new component primitives** (CLAUDE.md global rule).

### Established Patterns
- **`harness/` is physically separate from control flow inside `llm/`** — the architecture rule is
  that all orchestration is plain deterministic code and the LLM is a callable behind one trait,
  invoked at named decision points with validated output (ARCHITECTURE Pattern 1).
- **`LlmBackend` trait with multiple impls** (ARCHITECTURE Pattern 2) — add `mlx` and ensure
  `llama_cpp` (Metal) and `ollama` impls; `available()` returns the `Availability` that drives D-17.
- Cargo currently has `sqlx`, `serde`, `serde_json`, `tokio`, `chrono` — Phase 1 adds
  `async-openai`, `jsonschema`, and an HTTP client; criterion for the bench runner.

### Integration Points
- The `llm/` boundary is *called by* future consumers (Phase 2 clarify/router, Phase 2 search,
  Phase 3 surface) — Phase 1 must expose the typed verbs + availability signal those phases hook,
  but must NOT wire them into UI features itself (D-18).
- The benchmark runner reads the gold-fixture JSONL and the `LlmBackend` impls; it is operator-
  facing (CLI), not an end-user surface (D-19).

</code_context>

<specifics>
## Specific Ideas

- The user develops on **Apple Silicon** and specifically wants **MLX investigated and adopted as
  the default backend** — it is the Apple-native fastest path and sits behind the unchanged `/v1`
  boundary. Treat "verify MLX constrained-decoding support + benchmark MLX vs llama.cpp-Metal on
  Apple Silicon" as an **explicit research/spike task** the planner must include (STATE.md already
  flagged a Phase-1 benchmark-runner spike — this folds in).
- Eval fixtures are the **gold** of this phase: small but trustworthy, hand-authored, and the
  thing the adoption gate actually checks. Field-level accuracy over a "looks fine" parse rate.
- Degradation should *feel* like a calm plain GTD tool, not a broken AI app — the quiet indicator
  is informative, never a nag (carries Phase 0's journal-silence ethos forward).

</specifics>

<deferred>
## Deferred Ideas

- **Wiring parse/clarify/route into the capture/clarify UI + auto-filing** — Phase 2.
- **Live on-create embedding hooks + semantic search querying** — Phase 2 (Phase 1 only backfills).
- **Day-shape synthesis verb** and its eval coverage — Phase 3.
- **Remote (off-device) inference + consent gate + redaction** — deferred milestone; Phase 1 is
  on-device only (D-05).
- **In-process `llama-cpp-2` embedded inference** (no subprocess) — documented future variant; HTTP
  `/v1` is the Phase 1 path (D-01).
- **In-app benchmark GUI screen** — considered, not chosen; CLI + report is the Phase 1 form (D-19).
- **Backlog reprocessing of items captured while offline** — Phase 1 emits the "model returned"
  event (D-17); the actual reprocessing consumer is Phase 2.

</deferred>

---

*Phase: 1-Model Harness*
*Context gathered: 2026-06-15*
