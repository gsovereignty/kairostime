# Phase 1: Model Harness - Context

**Gathered:** 2026-06-15
**Updated:** 2026-06-16 — added the **bundled-sidecar** decision set (D-21..D-27); revises D-02/D-03. Plans 01-01..01-05 already executed; this update reshapes the remaining **01-06** re-plan.
**Updated:** 2026-06-16 (2nd session) — user directive: *build* the bundled auto-fetching sidecar now (never ask the user to install separate packages). Added the **sidecar-BUILD** decision set (D-28..D-34), resolving the three deferred open questions (packaging mechanism, readiness/health detection, weight-fetch implementation). A **new Phase 1 plan** delivers the sidecar; **01-06 is re-scoped** so its three live-verify gates run against the bundled sidecar instead of operator-started servers.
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
  In-process `llama-cpp-2` is a documented future option, **not** built this phase. *(Unchanged by
  the sidecar decision — the bundled server still speaks `/v1` over localhost; see D-21.)*
- **D-02:** *(REVISED 2026-06-16 by D-22/D-23.)* MLX is **no longer the bundled default**. It
  remains the Apple-native fast path and is still benchmarked, but as an **optional external `/v1`
  backend** the user points at (D-23) — not the shipping default — because `mlx-lm` (Python) is too
  heavy/fragile to bundle as a Tauri sidecar. Original intent ("MLX as the fastest path on Apple
  Silicon, behind the unchanged `/v1` boundary") is preserved via the external-override path (D-25).
- **D-03:** *(REVISED 2026-06-16 by D-22.)* **llama.cpp `llama-server` (Metal) is promoted from
  fallback to the bundled shipping default** (D-22) — one self-contained binary serving both
  grammar-constrained generation and embeddings, with the most mature GBNF support. It is now the
  primary path for all structured verbs, not just the verbs MLX can't do.
- **D-04:** **Ollama** remains a zero-config dev/benchmark swap option (same `/v1`), not the
  shipping default.
- **D-05:** **On-device only this phase.** Config can target only localhost/on-device backends;
  the consent + redaction path required for any remote use is **explicitly deferred** (spec §7 +
  CLAUDE.md). This makes the "model of the user never leaves the device in readable form"
  invariant (MODEL-06) trivially true.

### Bundled local-model runtime — the sidecar (added 2026-06-16; MODEL-01/02/06)
*Decision: the app should "just work" without the user manually starting model servers, while
keeping everything on-device and the `/v1` boundary intact. Chosen over (a) manual servers — poor
UX — and (b) in-process `llama-cpp-2` — kills runtime model-swap and the cross-`{model,backend,
hardware}` benchmarking this phase exists to enable. Sidecar is the middle path.*

- **D-21:** Local model servers are **bundled and lifecycle-managed by the app as Tauri sidecars**,
  not started manually by the user. Transport is unchanged (still HTTP `/v1` via `async-openai`,
  D-01): the app spawns the server and hands `OpenAiCompatBackend` a localhost URL it controls.
  **Supersedes 01-06's original "user starts servers on localhost" assumption.**
- **D-22:** **Bundled default runtime = llama.cpp `llama-server` (Metal)** — one self-contained
  binary serving generation (GBNF-constrained) AND embeddings (GGUF EmbeddingGemma). Revises
  D-02/D-03: llama.cpp-Metal is the shipping default for all structured verbs and embeddings.
- **D-23:** **MLX is an optional, user-selectable external backend, not bundled** (Python packaging
  burden). The MLX-vs-llama.cpp spike (01-06) still runs — via the external-override path (D-25) —
  and MLX is adopted per-verb only if it clears the value-accuracy gate (D-14).
- **D-24:** **Model weights are fetched on first AI use**, not bundled — pinned version + checksum
  verification, downloaded into the app data dir with a progress affordance. Keeps the app bundle
  light and the weight provenance pinned/inspectable.
- **D-25:** **Sidecar is the default; config can override the base URL to any external `/v1`
  backend** (MLX, Ollama, a dev `llama-server`). Preserves D-04 and the benchmark/experimentation
  purpose of the phase. Still **on-device only** per D-05 — override targets localhost/LAN dev
  backends, never cloud.
- **D-26:** **Server lifecycle = lazy spawn on first AI use, then kept warm**; shut down on app
  exit. App launch stays instant and capture stays fully model-free until AI is first used,
  reinforcing the standing exit check (D-17) and graceful degradation (D-15/D-16).
- **D-27:** Bundling/fetching the **`llama-server` binary and model weights introduces a new
  supply-chain trust boundary**. The blocking-human legitimacy gate (01-06 Task 1) **extends** to:
  pin the llama.cpp release (or build from source), verify the binary + weight checksums, and
  record provenance — same discipline as the `[ASSUMED]` crates (T-01-SC).

### Sidecar BUILD — packaging, fetch, lifecycle (added 2026-06-16, 2nd session; MODEL-01/02/05/06)
*User directive: the app must "just work" with zero manual install — it ships/fetches everything
itself. These decisions BUILD what D-21..D-27 committed to but deferred. A new Phase 1 plan
implements them; 01-06 then live-verifies against this sidecar (not operator-started servers).*

- **D-28:** **Default chat model = Qwen2.5-7B-Instruct, Q4_K_M (~4.4GB GGUF)**, auto-fetched on
  first AI use, pinned to a HuggingFace repo id + revision with a verified checksum (D-24/D-27).
  Chosen for strongest small-model structured/JSON output + instruction-following with excellent
  GBNF compatibility, comfortable on Apple-Silicon unified memory. The final adoption is still
  confirmed by the 01-06 value-accuracy gate (D-14) and recorded in `eval-baseline.json` —
  Q5_K_M / Q8_0 are the documented fallbacks only if Q4 fails the per-verb floors. (Embeddings
  remain **EmbeddingGemma 308M q4**, D-08, fetched the same way.)
- **D-29:** **First-run weight fetch is background + quiet progress, never blocking.** The app
  stays fully usable model-free while the ~4.4GB download runs; the existing
  `ModelFreeIndicator` (D-20 feature component) is **extended to a calm "preparing model — X%"
  state**. AI verbs light up when ready (readiness flips per D-33). No modal, no nag — carries the
  D-15 ethos. (Reuse existing shadcn primitives only; no new `src/components/ui/` primitive.)
- **D-30:** **Offline / download-failure at first AI use → stay model-free, auto-retry.** Reuse the
  D-17 degradation path: app works as a plain GTD tool, the indicator shows a quiet
  "model unavailable — will prepare when online", and the fetch auto-retries on the next AI use /
  connectivity. No error wall.
- **D-31:** **The `llama-server` (Metal) binary is BUNDLED prebuilt inside the signed app via
  Tauri `externalBin`** — pinned to a specific llama.cpp release tag, checksum-verified at
  build/package time (extends D-27). **Only the weights are fetched at runtime.** Rationale: a
  fetched *unsigned executable* trips macOS Gatekeeper/notarization, whereas a binary bundled in
  the signed+notarized app does not; data files (weights) have no such issue. "Auto-fetch
  whatever it needs" still holds for the heavy part (the weights). *(Build-from-source at package
  time was considered — more provenance but heavier CI; deferred unless the prebuilt supply chain
  is rejected at the legitimacy gate.)*
- **D-32:** **Bundled-binary target now = Apple Silicon macOS only** (`aarch64-apple-darwin`,
  Metal) — matches the dev machine, D-22's Metal default, and the desktop-first roadmap. One
  `externalBin` target; other arches (Intel macOS, Windows, Linux) add later with no harness code
  change (the `/v1` boundary is unchanged).
- **D-33:** **Readiness detection = poll llama-server `/health` until 200 (bounded timeout)**, then
  let the existing `availability.rs` probe (D-17) flip to Reachable and emit the transition-only
  "model returned" event. **Lifecycle reuses the 01-05 availability seam** — the manager does not
  invent a parallel availability signal. **Port = OS-assigned ephemeral** (avoids clashes),
  config-overridable per D-25. *(Claude/planner discretion on the exact ephemeral-port mechanism
  and the warm-keep timer; lazy-spawn / keep-warm / shutdown-on-exit lifecycle is fixed by D-26.)*
- **D-34:** **Any spawn/health failure (binary fault, port clash, OOM, weights missing) folds into
  one unified model-free degradation path** — availability reports Unavailable, the
  `ModelFreeIndicator` shows the calm model-free state, capture/lists/tickler/journal keep working
  (D-15/16/17), with bounded auto-retry on next AI use. No separate error surface, no error walls.

### 01-06 re-scope (this session)
- **D-35:** **01-06's three live-verify gates run against the bundled sidecar, not
  operator-started servers** (resolves the contradiction where D-21 superseded 01-06's "user starts
  servers" assumption but the plan text still read manual). The sidecar's auto-fetch supplies the
  weights; Task 1's legitimacy gate now covers the **bundled binary + fetched weights** (already
  per D-27); Tasks 2–3 (measured baseline floors → `PLACEHOLDER_FLOORS`, live derived-only embedding
  backfill, cross-hardware benchmark row, model-killed capture check) exercise the app-managed
  sidecar. The new sidecar-BUILD plan is sequenced **before** 01-06 (01-06 stays last in the phase).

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
- ~~**Sidecar packaging mechanism**~~ — RESOLVED 2nd session: D-31 (bundle prebuilt `llama-server`
  via Tauri `externalBin`, signed app) + D-32 (`aarch64-apple-darwin`/Metal only now) + D-33
  (OS-assigned ephemeral port). Remaining planner discretion: exact invocation flags.
- ~~**Server readiness/health detection**~~ — RESOLVED 2nd session: D-33 (poll `/health` until 200,
  then reuse `availability.rs` to flip Reachable + emit "model returned"). Warm-keep timer is
  planner discretion within the D-26 lazy-spawn/keep-warm/shutdown lifecycle.
- ~~**Weight fetch implementation**~~ — RESOLVED 2nd session: D-28 (pinned HF repo+revision+checksum
  for Qwen2.5-7B-Instruct Q4_K_M + EmbeddingGemma 308M q4) + D-29 (background fetch, quiet progress
  via extended `ModelFreeIndicator`) + D-30 (offline→model-free+auto-retry). Remaining planner
  discretion: resume/retry mechanics and the exact app-data-dir layout for fetched weights.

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
- **In-process `llama-cpp-2` embedded inference** (no subprocess) — documented future variant for a
  "single-binary ship" milestone *after* benchmarking picks winners; HTTP `/v1` + bundled sidecar is
  the Phase 1 path (D-01/D-21). Considered and rejected for now: kills runtime model-swap + the
  cross-hardware benchmarking this phase exists to enable.
- **MLX as the bundled default** — considered, rejected (D-23): `mlx-lm` is Python and too
  heavy/fragile to package as a sidecar. MLX stays available as an external `/v1` backend (D-25).
- **Shipping model weights inside the app bundle** — rejected (D-24) in favour of verified
  fetch-on-first-run; bundling would bloat the download and re-ship on every update.
- **In-app benchmark GUI screen** — considered, not chosen; CLI + report is the Phase 1 form (D-19).
- **Backlog reprocessing of items captured while offline** — Phase 1 emits the "model returned"
  event (D-17); the actual reprocessing consumer is Phase 2.

</deferred>

---

*Phase: 1-Model Harness*
*Context gathered: 2026-06-15; sidecar decision set (D-21..D-27) added 2026-06-16; sidecar-BUILD decision set (D-28..D-35) added 2026-06-16 (2nd session)*
