<!-- GSD:project-start source:PROJECT.md -->

## Project

**Kairostime**

Kairostime is a local-first, sovereign daily companion that answers one question
well, every day, for life: **what should I do today — and why?** It is a GTD
engine (capture, clarify, organize, reflect, engage) fused with a companion layer
that learns who you are by watching what you actually do — especially the times
you override its suggestions and say *why*. Built for an individual who wants a
trustworthy thinking partner that runs on their own hardware and never sends the
model of them to the cloud in readable form.

**Core Value:** The morning surface must reliably produce **2–3 qualitatively different day-shapes,
each carrying a truthful "why" (task → project → area → what you said matters),
and capture the one-sentence override** that feeds tomorrow's answer. If
everything else fails, this daily loop — surface, choose-or-override, learn — must
work. The override reason is the gold; the learning signal is what you did
instead, and why.

### Constraints

- **Privacy**: Model-of-user and personal data never leave the user's devices in readable form — On-device generation/embedding by default; any remote use requires explicit consent + redaction (deferred this milestone).
- **Tech stack**: Stack-agnostic pending research — Spec deliberately does not commit; research recommends a 2025 local-first + on-device-LLM stack for approval.
- **Platform**: Desktop-first; data model CRDT/sync-ready — Mobile + sync are later milestones, but the data model must not require a rewrite to add them.
- **AI**: Model-agnostic, hardware-aware, experiment-friendly — Must support swapping parse/clarify/route + embedding backends and benchmarking across models and machines.
- **UX**: Override path ≤ one sentence — A hard constraint; anything more starves the learning engine.
- **Data integrity**: Original captures immutable; router writes only derived items — Trust guardrail; auto-filed items always one-tap recategorizable.
- **Anti-pattern guardrails**: anti-sycophancy, no motivational slop, system-as-procrastination, dependency, self-model drift, panopticon cost, third-party consent, lock-in — Designed against per spec §7; open-format, portable, user-owned artifacts.

<!-- GSD:project-end -->

<!-- GSD:stack-start source:research/STACK.md -->

## Technology Stack

## The one decision that shapes everything: language + harness boundary

## Recommended Stack

### Core Technologies

| Technology | Version | Purpose | Why Recommended |
|------------|---------|---------|-----------------|
| **Rust** | 1.83+ (edition 2021) | Harness host language — owns the loop, persistence, CRDT, embeddings, vector index, model HTTP client | One deterministic language for the entire backend; no GC; best-in-class CRDT (Loro), vector (LanceDB/Qdrant), and llama.cpp bindings are Rust-native. Aligns with "harness owns the loop." |
| **Tauri** | 2.10.x (stable Mar 2026) | Desktop app framework (Rust core + system WebView frontend) | ~12 MB bundles vs ~180 MB Electron, ~85 MB RAM vs ~450 MB, sub-2s cold start. Sandboxed frontend, capability-gated native access — the sovereign/privacy-aligned choice. Tauri 2 added stable iOS/Android (Q4 2025), so the **same Rust harness extends to the deferred mobile milestone without a rewrite.** |
| **SQLite** | 3.46+ (via `sqlx`/`tauri-plugin-sql` 2.3.x) | Embedded relational store for the unified "item with a type" model | The local-first default; single-file, embeddable, transactional, portable. Backs the unified item table (shared fields + type-specific JSON). Open-format and inspectable — satisfies the no-lock-in / portable-artifacts constraint. |
| **Loro** | 1.13.2 (Jun 2025) | CRDT layer over the item model — makes the data model sync-ready from day one | Rust-native CRDT (also JS/WASM + Swift), fastest in 2025 benchmarks, smallest encoded docs, rich-text + Movable-Tree + ephemeral/awareness, built-in version control/time-travel. **Forced by the CRDT/sync-ready constraint:** wrapping items in Loro now means E2E-encrypted multi-device sync slots in later with no model rewrite. |
| **llama.cpp `llama-server`** | latest (rolling) | Default local LLM backend behind the OpenAI-compatible boundary | GGUF runs everywhere (Metal/Apple Silicon, CUDA, Vulkan, CPU) — directly satisfies "heterogeneous hardware." Native **GBNF grammar + JSON-Schema constrained decoding** (and LLGuidance), satisfying the grammar-constrained-parsing requirement. The reference implementation everyone else mirrors. |
| **EmbeddingGemma** | 308M (q4) | On-device embedding model for offline semantic search | Highest-ranked open multilingual embedding model under 500M on MTEB; runs in <200 MB RAM quantized; Matryoshka dims (768→128). Generated locally via the backend's `/v1/embeddings` — never leaves the device. |
| **LanceDB** | 0.x (embedded, Rust crate) | Local vector store for offline semantic search | Embedded, in-process, file-based, zero-copy; ~4 MB idle / ~150 MB searching — "the SQLite of vector DBs." No server/port. Rust-native. Portable on-disk format. Aligns with offline + sovereign + inspectable. |

### Supporting Libraries

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| `tauri-plugin-sql` | 2.3.2 (Feb 2026) | SQLite access from the Tauri app via `sqlx` | Default DB access path; enable the `sqlite` feature. Requires Rust ≥ 1.80. |
| `sqlx` | 0.8.x | Async, compile-time-checked SQL | Underlies the SQL plugin; use directly in the Rust harness for typed queries against the item model. |
| `loro` (crate) | 1.13.x | Rust binding for the CRDT layer | Wrap item documents; export/import binary updates for the future sync relay. |
| `llama-cpp-2` (utilityai/llama-cpp-rs) | 0.1.147 (Jun 2026) | Optional **in-process** llama.cpp binding (Metal/CUDA/Vulkan features) | Use **only if** you want zero-subprocess embedded inference instead of talking to `llama-server` over HTTP. Default path is HTTP for backend-agnosticism; this is the "embed it" variant. |
| `async-openai` | latest | Typed Rust client for the OpenAI-compatible boundary | The harness's seam to every backend (llama.cpp/Ollama/mistral.rs/LM Studio). One client, many backends — this is what makes model/hardware experiments a config change. |
| `lancedb` (crate) | latest | Embedded vector store API | Notes/semantic-search index; store embedding + item id, ANN query offline. |
| `mistralrs-server` | latest | Alternative local backend with `regex`/`lark`/`json_schema`/`llguidance` grammar types | When you want a single Rust-native server with the richest structured-decoding options and built-in multi-worker load balancing for benchmarking. |
| `serde` / `serde_json` | 1.x | (De)serialization of items, dossier, exemplars | Everywhere; the open-format artifacts (dossier, heuristics, few-shot exemplars) are serde-serialized JSON/JSONL — inspectable and portable. |
| `jsonschema` | latest | Validate constrained-decoding output against the schema | Defense-in-depth after grammar decoding; reject/repair malformed parses before they touch the immutable inbox. |

### Development Tools

| Tool | Purpose | Notes |
|------|---------|-------|
| `cargo` + `cargo-tauri` (Tauri CLI 2.x) | Build/dev/bundle | `cargo tauri dev` / `cargo tauri build`. |
| **Frontend: React or Svelte + shadcn/ui** | WebView UI for the morning surface | Per project UI guidance, **reuse existing shadcn components — do not author new component primitives.** Svelte gives smaller bundles; React gives the largest shadcn ecosystem. Either is fine — the harness is in Rust. |
| Ollama | Optional zero-config local backend for early dev & non-technical model swapping | Keeps multiple models warm (`OLLAMA_MAX_LOADED_MODELS`); easiest "pull a model and go." Speaks the same `/v1` API, so it is a drop-in backend for the harness. |
| `huggingface-cli` | Pull GGUF / EmbeddingGemma weights | For the model-experimentation workflow. |
| `criterion` | Benchmark harness | Standardize the "same tasks across models/machines" comparison the project requires. |

## How the model-agnostic, hardware-aware, grammar-constrained requirement is satisfied

- **Model-agnostic:** the harness only knows the OpenAI-compatible HTTP boundary (`/v1/chat/completions`, `/v1/embeddings`). Backend is a URL + model name in config. llama.cpp, Ollama, mistral.rs, LM Studio, and MLX-backed servers all satisfy it.
- **Hardware-aware / experiment-friendly:** the same GGUF runs on Apple Silicon (Metal), NVIDIA (CUDA), and CPU/Vulkan. Swapping hardware = pointing the harness at a different backend host (e.g. a desktop with a CUDA GPU vs. an M-series laptop). A `criterion`-based bench runner replays a fixed task suite (parse/clarify/route fixtures) against each `{model, backend, hardware}` triple and records latency + parse-validity. This directly implements "run the same tasks against multiple models/machines and compare."
- **Grammar / structured decoding:** parse/clarify/route prompts attach a GBNF grammar or JSON Schema (`response_format: {type: "json_schema", schema: ...}` on llama.cpp, or `grammar: {type: "json_schema"|"lark"|"regex"|"llguidance"}` on mistral.rs). The decoder is *constrained at sampling time*, so output is structurally valid by construction. **Known gotcha (verified):** llama.cpp had 2025 bugs where `json_schema` under `response_format` on the `/v1` endpoint was flaky and where `grammar` + `json_schema` couldn't both be set — pin a recent build and validate output with `jsonschema` as a backstop. (PITFALLS.)
- **Apple Silicon specialization (optional):** if you want the absolute fastest token/s on M-series for the depth-layer syntheses, an **MLX**-backed server is the Apple-native path. It still sits behind the same `/v1` boundary, so it is just another backend — no harness change.

## Architecture seam (how the pieces connect)

## Installation

# App scaffold (Rust + Tauri 2 + chosen frontend)

# Rust harness crates (Cargo.toml)

#   tauri = "2"

#   tauri-plugin-sql = { version = "2", features = ["sqlite"] }

#   sqlx = { version = "0.8", features = ["sqlite", "runtime-tokio"] }

#   loro = "1"

#   lancedb = "*"

#   async-openai = "*"

#   serde = { version = "1", features = ["derive"] }

#   serde_json = "1"

#   jsonschema = "*"

# Optional in-process inference instead of HTTP:

#   llama-cpp-2 = { version = "0.1", features = ["metal"] }   # or "cuda" / "vulkan"

# Default local backend (one of):

#   or:  curl -fsSL https://ollama.com/install.sh | sh

#   or:  cargo install mistralrs-server --features metal   # (or cuda)

# Models (GGUF + embeddings) — pulled locally, never leave device

## Alternatives Considered

| Recommended | Alternative | When to Use Alternative |
|-------------|-------------|-------------------------|
| **Tauri 2 (Rust)** | Electron | Only if you need a specific Electron-only plugin with no Tauri equivalent, or your whole team is JS-only. You lose the sovereign/footprint advantages and the single-language harness. |
| **Rust harness** | Python harness (FastAPI + llama-cpp-python) | If the team is Python-first and desktop packaging isn't a hard requirement. Worse for desktop distribution and you lose the Loro/LanceDB native integration. |
| **Loro** | Automerge 3.0 | If you specifically want Git-like per-change history/branching as a first-class product feature. Automerge has larger WASM bundle + init cost; Loro wins on raw perf and encoded size. |
| **Loro** | Yjs | If the harness were JS-first (Yjs is the JS incumbent, ~920K weekly downloads, huge binding ecosystem). In a Rust harness, Loro is the native fit. |
| **Loro** | cr-sqlite / SQLite-Sync (CRDT-in-SQLite) | If you want CRDT semantics applied directly to SQLite rows with table-level merge and minimal app code. Viable, but couples your CRDT model to a SQLite extension; Loro keeps the CRDT as an inspectable, portable document layer independent of the store. Worth a spike. |
| **llama.cpp `llama-server`** | mistral.rs | When you want one Rust-native server with the richest grammar options (`lark`/`regex`/`llguidance`) and built-in multi-worker load balancing for the benchmark harness. |
| **llama.cpp `llama-server`** | Ollama | For the easiest model-swap UX and dev ergonomics; great default for non-technical model experimentation. Slightly less control over sampling/grammar than raw llama.cpp. |
| **LanceDB** | sqlite-vec | If you want vectors to live *inside* the same SQLite file as the items (one file, one backup, brute-force "fast enough" search). Excellent for a smaller corpus and maximal portability; LanceDB scales better as the notes corpus grows and indexing matters. **Spike both — sqlite-vec may be the simpler day-one choice given everything else is already in SQLite.** |
| **LanceDB** | Qdrant (embedded) | If you later need rich payload filtering + top-50+ ANN at scale. Heavier (~400 MB RAM resident); overkill for a single-user desktop corpus. |
| **EmbeddingGemma** | Nomic Embed v2 (137M) | If you want the smallest CPU-only footprint with Matryoshka + 8192-token context. Excellent edge choice; slightly behind EmbeddingGemma on multilingual MTEB. |

## What NOT to Use

| Avoid | Why | Use Instead |
|-------|-----|-------------|
| Electron for a new sovereign app | ~15x bundle, ~5x RAM, larger attack surface, more CVE exposure; contradicts the lightweight-sovereign goal | Tauri 2 |
| A cloud LLM API as the default path | Violates the non-negotiable "model-of-user never leaves the device in readable form" | Local backend behind the `/v1` boundary; cloud only as explicit, redacted, consented opt-in (deferred milestone) |
| Hard-coding one model/runtime in the harness | Violates the model-agnostic, hardware-experimentation requirement | OpenAI-compatible boundary + config-selected backend |
| Prompt-only "please return JSON" parsing | Unreliable; produces malformed output that corrupts the clarify pipeline | GBNF / JSON-Schema **constrained decoding** + `jsonschema` validation backstop |
| "Embedding soup" as the memory/dossier store | Spec explicitly rejects it ("structured multi-layer memory, not embedding soup"); opaque and uninspectable | Structured SQLite/JSON artifacts (dossier, heuristics, exemplars); vectors used only for notes search |
| Live fine-tuning / opaque weight updates for "learning" | Violates inspectable/portable/no-lock-in constraint | Update structured artifacts (dossier, weighting heuristics, few-shot exemplar JSONL) — readable and correctable |
| Mutating original captures | Violates the immutability/trust guardrail | Append-only inbox; router writes only *derived* items |
| A separate vector *server* (Pinecone/Weaviate/standalone Qdrant) | Requires a running service/port; breaks "fully offline," adds ops weight | Embedded LanceDB or sqlite-vec |

## Stack Patterns by Variant

- Use **sqlite-vec** inside the same SQLite file as items, and keep Loro updates in a sibling table.
- Because one file = one backup = one inspectable artifact; everything the user owns travels together.
- Use **LanceDB** alongside SQLite.
- Because LanceDB's disk-based indexing and low idle RAM scale better than brute-force sqlite-vec.
- Add an **MLX**-backed server as an additional backend behind the same `/v1` boundary.
- Because MLX is the Apple-native fast path; no harness change since the boundary is unchanged.
- Use **`llama-cpp-2`** in-process with the `metal`/`cuda`/`vulkan` feature instead of HTTP to `llama-server`.
- Because it removes the external server process — at the cost of recompiling per backend and losing trivial runtime model-swap. Keep the HTTP path as the default for experimentation.

## Version Compatibility

| Package | Compatible With | Notes |
|---------|-----------------|-------|
| `tauri@2.10` | `tauri-plugin-sql@2.3.2` | Plugin requires Rust ≥ 1.80; Tauri 2.x core. |
| `tauri-plugin-sql@2.3.2` | `sqlx@0.8` (sqlite feature) | Plugin wraps sqlx; pin together. |
| `loro@1.13` | Rust 1.83+ | Binary update format stable in 1.x; safe for future sync relay. |
| `llama-server` (`response_format: json_schema`) | recent builds only | 2025 bugs (#11988, #11847) on the `/v1` endpoint — pin a current build and validate output; do not set `grammar` + `json_schema` simultaneously. |
| `EmbeddingGemma` q4 | any `/v1/embeddings`-capable backend | <200 MB RAM quantized; choose Matryoshka dim (e.g. 256/512) consistently across index + query. |

## Sources

- WebSearch — Tauri vs Electron 2025/2026 (bundle/RAM/security): raftlabs, tech-insider, bnowdev — MEDIUM (figures vary by source; directional consensus HIGH)
- WebSearch + docs.rs — Tauri stable **2.10.1** (Mar 2026), `tauri-plugin-sql` **2.3.2** (Feb 2026) — HIGH
- GitHub releases (WebFetch) — Loro **1.13.2** (Jun 2025), Rust + ephemeral/awareness + rich text — HIGH
- Context7 `/loro-dev/loro` + `/websites/loro_dev` — Loro CRDT capabilities (P2P sync, merge, version control) — HIGH
- WebSearch — CRDT comparison (Loro fastest/smallest, Automerge history model, Yjs incumbent): velt, pkgpulse, loro.dev/docs/performance — MEDIUM-HIGH
- WebSearch — cr-sqlite / SQLite-Sync CRDT-in-SQLite option: sqliteai, debugg.ai — MEDIUM
- WebSearch + GitHub (WebFetch) — `llama-cpp-2` / utilityai **0.1.147**, Metal/CUDA/Vulkan features — HIGH
- WebSearch — llama.cpp GBNF + JSON-Schema constrained decoding, LLGuidance: deepwiki, llama.cpp grammars README — HIGH
- WebSearch — llama.cpp `response_format: json_schema` bugs #11988/#11847 — HIGH (official issue tracker)
- WebSearch — mistral.rs grammar types (`regex`/`lark`/`json_schema`/`llguidance`) + load balancing + OpenAI compat; Ollama `/v1` + multi-model: github mistral.rs HTTP.md, markaicode — MEDIUM-HIGH
- WebSearch — EmbeddingGemma 308M MTEB-leading <500M, <200MB RAM; Nomic Embed v2 137M: developers.googleblog, huggingface, bentoml — HIGH
- WebSearch — LanceDB embedded (4MB idle/150MB search, zero-copy) vs Qdrant (400MB); sqlite-vec v0.1.0 stable pure-C: encore.dev, lancedb.com, alexgarcia.xyz, threads benchmark — MEDIUM-HIGH

<!-- GSD:stack-end -->

<!-- GSD:conventions-start source:CONVENTIONS.md -->

## Conventions

Conventions not yet established. Will populate as patterns emerge during development.
<!-- GSD:conventions-end -->

<!-- GSD:architecture-start source:ARCHITECTURE.md -->

## Architecture

Architecture not yet mapped. Follow existing patterns found in the codebase.
<!-- GSD:architecture-end -->

<!-- GSD:skills-start source:skills/ -->

## Project Skills

No project skills found. Add skills to any of: `.claude/skills/`, `.agents/skills/`, `.cursor/skills/`, `.github/skills/`, or `.codex/skills/` with a `SKILL.md` index file.
<!-- GSD:skills-end -->

<!-- GSD:workflow-start source:GSD defaults -->

## GSD Workflow Enforcement

Before using Edit, Write, or other file-changing tools, start work through a GSD command so planning artifacts and execution context stay in sync.

Use these entry points:

- `/gsd-quick` for small fixes, doc updates, and ad-hoc tasks
- `/gsd-debug` for investigation and bug fixing
- `/gsd-execute-phase` for planned phase work

Do not make direct repo edits outside a GSD workflow unless the user explicitly asks to bypass it.
<!-- GSD:workflow-end -->

<!-- GSD:profile-start -->

## Developer Profile

> Profile not yet configured. Run `/gsd-profile-user` to generate your developer profile.
> This section is managed by `generate-claude-profile` -- do not edit manually.
<!-- GSD:profile-end -->
