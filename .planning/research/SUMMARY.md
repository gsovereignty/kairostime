# Project Research Summary

**Project:** Kairostime
**Domain:** Local-first sovereign GTD engine + on-device AI companion (desktop, single-user, model-agnostic)
**Researched:** 2026-06-14
**Confidence:** HIGH

## Executive Summary

Kairostime fuses two product lineages — the GTD task manager and the AI journaling companion — into a product no current competitor occupies: a sovereign, local-first daily advisor that learns from what you actually do and tells you the hard thing. The expert approach to building this in 2026 is a deterministic Rust harness (Tauri 2) that owns all orchestration and calls an on-device LLM only at named decision points across a stable, OpenAI-compatible HTTP boundary. This is not an "agent" architecture; it is deterministic code with one swappable, grammar-constrained model callee. The most important design decision — forced by the model-agnostic constraint — is adopting the `/v1/chat/completions` + `/v1/embeddings` boundary as the single seam between harness and backend. Every serious local runtime (llama.cpp, Ollama, mistral.rs, MLX) speaks this protocol, making backend swap a configuration change rather than a code change.

The product's value compounds through a tight daily loop: surface 2–3 qualitatively different day-shapes with a truthful "why" leverage chain (task → project → area → stated values), capture the one-sentence override, and route that reason into inspectable structured artifacts that make tomorrow's surface better. The learning engine's inputs are override reasons; its outputs are human-readable dossier entries, weighting heuristics, and few-shot exemplars the user can correct. This is the anti-thesis of embedding-soup memory — it is the structural precondition for anti-sycophancy, which requires tracking stated values and observed behavior as separate stores so the gap can be named with evidence.

The three risks that most threaten this milestone are: (1) a data model that looks CRDT-ready but quietly blocks sync later — the fix is client-generated UUIDs, soft-deletes only, and an append-only op log from day one; (2) grammar-constrained decoding that guarantees structural validity but silently produces semantically wrong values — the fix is a held-out parse/clarify eval set that measures value accuracy, not just parse rate; and (3) day-one emptiness causing churn before depth compounds — the fix is shipping a fully useful GTD tool with zero AI dependency before any depth layer is surfaced.

---

## Key Findings

### Recommended Stack

The stack is shaped by two constraints that interact: the harness must be deterministic native code, and the model backend must be swappable at config time. These force a Rust/Tauri 2 harness talking to all backends over the OpenAI-compatible HTTP boundary. Rust gives single-language deterministic orchestration with native CRDT (Loro), vector (LanceDB/sqlite-vec), and llama.cpp bindings; Tauri 2 gives ~12 MB bundles, ~85 MB RAM, and the same Rust harness extending to the deferred mobile milestone without a rewrite.

For day-one simplicity, the vector store recommendation leans toward **sqlite-vec** co-located in the same SQLite file — single file, single backup, zero separate process. If the notes corpus grows and indexed ANN matters later, migrate to standalone LanceDB. The CRDT layer recommendation is the **merge-envelope** pattern (client UUIDs + append-only op log) without adopting a full CRDT engine yet — Loro/Automerge are the correct future fold target; pulling them in day one adds overhead with no benefit on a single device.

**Core technologies:**
- **Rust 1.83+ / Tauri 2.10.x**: harness host + desktop app framework — sovereign, tiny footprint, same harness extends to mobile later
- **SQLite 3.46+ via sqlx / tauri-plugin-sql 2.3.x**: unified item store — local-first default, single file, open format
- **Merge-envelope pattern (client UUIDs + op log)**: CRDT-readiness without the engine — defer Loro/Automerge until the sync milestone
- **llama.cpp `llama-server`** (default backend): GGUF runs everywhere (Metal/CUDA/Vulkan/CPU); GBNF + JSON-Schema constrained decoding; behind the `/v1` boundary
- **sqlite-vec** (day-one vector store): co-located in SQLite file; migrate to LanceDB when corpus grows
- **EmbeddingGemma 308M q4**: on-device embeddings, <200 MB RAM, fully offline
- **async-openai crate**: typed Rust client that makes all backends (llama.cpp, Ollama, mistral.rs, MLX) interchangeable
- **React or Svelte + shadcn/ui** (existing components only): dumb WebView frontend over Tauri IPC

### Expected Features

The product must carry day-one GTD utility while quietly generating the corpus the depth layer needs. These are two distinct functional layers with different timelines.

**Must have (table stakes — GTD core, the "carry"):**
- Frictionless capture: immutable, offline, never blocks on model
- Natural-language date parsing ("next Monday" → `defer_until`)
- All seven GTD lists (Inbox, Next Actions, Projects, Waiting For, Someday/Maybe, Calendar, Reference)
- Tickler / `defer_until` with daily sweep; soft vs. hard landscape never conflated
- Clarify: LLM classify + one-tap accept/edit + confidence-gated auto-filing
- Morning surface: 2–3 qualitatively different day-shapes, each with the "why" leverage chain
- One-sentence override path ("doing X instead, because Y") — hard UX constraint
- Daily journal + weekly synthesis (Phase 0 substrate seed — corpus generator)
- Model harness with graceful degradation to plain GTD

**Should have (differentiators — add as corpus accumulates):**
- Learning engine: route override reasons into dossier / weighting heuristics / exemplars
- Inspectable, correctable learning view (every belief traceable to its source signal)
- Agent-driven weekly review: surfaces stalls, orphaned actions, drift from horizons
- Charter to disagree + values-vs-behavior gap surfacing (requires two separate memory stores)
- Confidence-gated auto-routing + trust ramp driven by real accept-rate
- Companion wake-up: pattern detection, dossier maturation, proactive surfacing, grounded motivation
- Monthly reflection artifact
- Notes knowledge graph + local semantic search

**Defer to next milestone (v2+, explicit scope boundary):**
- Quarterly horizon review and annual arc letter
- Unique-ability hypothesis discovery
- Mobile UI
- Multi-device E2E-encrypted sync / CRDT merge
- Live ingestion bridges (Telegram/WhatsApp) — retain/evaporate + consent policy unresolved

### Architecture Approach

The architecture is five concentric layers on one unified store, with a strict rule that makes everything coherent: every harness component is deterministic code; the LLM is a validated callee invoked at named decision points only. The LLM does not run the loop. The store uses a unified "item with a type" model (shared fields + typed payload) with an append-only op log for CRDT-readiness. GTD lists are views/queries over items, not separate tables. The learning layer is structured artifacts (dossier, heuristics, exemplars) the user can read and edit — never opaque weights or embedding-only memory.

**Major components:**
1. **Capture pipeline** — accepts raw input from any frontend, writes immutable inbox item, returns instantly with no model call
2. **Clarify / Router** — classifies inbox items (confidence-gated), writes only derived items, queues ambiguous for one-tap review
3. **LLM harness (single swappable boundary)** — `LlmBackend` trait with typed verbs (parse / classify / route / embed / synthesise); GBNF grammar on every structured call; availability check drives graceful degradation
4. **Surface / Decision engine** — deterministically gathers candidates, ranks with weights + dossier, calls LLM only to shape 2–3 day options with their "why"; records override
5. **Learning / Dossier layer** — routes each override reason to the artifact it informs; LLM synthesis runs only at review time, never inside the daily loop
6. **Store (SQLite + sqlite-vec + op log)** — single file; items + vectors + CRDT-ready op log; lists are views
7. **Tickler** — daily deterministic sweep; entirely model-free

### Critical Pitfalls

1. **Non-CRDT data model** — the rewrite the project explicitly wants to avoid. Use client-generated UUIDs, soft-deletes (tombstones) only, and an append-only op log from day one. Never autoincrement IDs on synced tables. This is a Phase 0 decision; wrong here means a migration that cannot be undone.

2. **Grammar-constrained decoding produces valid JSON with wrong values** — looks like it's working while quietly mis-filing items. Build a held-out parse/clarify eval set that measures value accuracy, not just parse rate, as part of the harness in Phase 1. Constrain structure only; use reason-then-emit two-step for reasoning fields; validate every candidate model against the eval set before adopting.

3. **Day-one emptiness churn** — the depth layer needs weeks of corpus before it says anything worth saying. Ship a complete, pleasant GTD tool that works with zero AI in Phase 1; the companion stays explicitly silent early, framed as "building substrate" not broken.

4. **Multi-layer memory becomes opaque and contradictory** — silent summarization drift turns the dossier into a liability. Timestamp and version every memory belief, make every belief traceable to its source signal, treat dossier updates as reviewable diffs. The provenance schema must be in place from Phase 0 — retrofitting it later is a memory migration.

5. **Anti-sycophancy fails in both directions** — the small instruct-tuned model glazes by default (RLHF baked in), or over-correction produces nagging. Track stated values and observed behavior as separate stores so the companion reports a computed gap from data; ground every challenge in the user's own words; ration cadence to bounded review moments.

---

## Implications for Roadmap

The dependency chain in FEATURES.md and the build order in ARCHITECTURE.md point to the same phase structure. The governing rule: **deterministic substrate before model, model boundary before model features, the override-learning loop last because it consumes the surface's output.**

### Phase 0: Foundation — Store, Data Model, and Substrate Seed

**Rationale:** Everything downstream depends on the store being correct. The CRDT-readiness decisions (UUIDs, op log shape, soft-deletes, positional keys) must be locked before any feature touches the schema. The daily journal and first dossier draft also start accumulating corpus from day one — they run silently but generate the substrate the companion needs in Phase 3. Phase 0 is the only phase where getting it wrong costs a rewrite.

**Delivers:** Unified item model + op log + migrations; daily journal UI with gentle nudge; first dossier draft (versioned, with provenance schema baked in); retention policy documented; graceful-degradation availability flag wired into LLM harness.

**Addresses:** CRDT-ready data model, dossier provenance schema, retention policy design.

**Avoids:** Pitfall 1 (non-CRDT schema), Pitfall 4 (opaque memory — provenance from the start), Pitfall 6 (over-capture — retention policy designed before ingestion).

**Research flag:** Standard patterns — no additional research phase needed. Op-log + merge-envelope is well-documented.

---

### Phase 1: GTD Core — Capture, Clarify, Organize, Tickler, Surface

**Rationale:** The product's "carry" — day-one utility that prevents week-one churn while the depth layer warms up. Morning surface, one-sentence override, and full GTD list set must all be working and pleasant before any learning engine ships. This phase also stands up the LLM harness boundary with grammar-constrained backend and the held-out eval set that gates model adoption. Graceful degradation to plain GTD is a Phase 1 exit criterion.

**Delivers:** Capture pipeline (immutable inbox, NL date parsing, offline-always); full clarify/router (confidence-gated, one-tap, trust guardrail); all seven GTD lists as views; tickler + daily sweep; morning surface (2–3 day-shapes + "why" leverage chain); one-sentence override capture; LLM harness (`LlmBackend` trait + llama.cpp default + Ollama alt + GBNF grammars); held-out parse/clarify eval set; graceful degradation verified.

**Uses:** Rust/Tauri 2, SQLite + sqlx, async-openai, llama.cpp llama-server with GBNF, sqlite-vec.

**Implements:** Capture pipeline, Clarify/Router, GTD store (views), Tickler, Surface/Decision engine, LLM harness.

**Avoids:** Pitfall 2 (grammar degradation — eval set built here), Pitfall 3 (day-one emptiness — standalone GTD value delivered here), cross-hardware inference (benchmark harness + async model calls here).

**Research flag:** Needs research phase. GBNF authoring per verb, `response_format` bug workarounds on current llama.cpp, and cross-hardware benchmark runner design warrant a planning-time spike.

---

### Phase 2: Learning Engine — Override Routing, Artifacts, Trust Ramp

**Rationale:** Closes the feedback loop. Override reasons from Phase 1 have been accumulating; Phase 2 routes them into dossier updates, weighting heuristics, and few-shot exemplars, and feeds them back into the next day's surface. Trigger: enough overrides and corpus exist to route from (typically several weeks of Phase 1 use).

**Delivers:** Learning/Dossier router (override reason → artifact); inspectable learning view (every belief traceable to source + timestamp); weighting heuristics and few-shot exemplar store; agent-driven weekly review; confidence-gated auto-routing calibrated to real accept-rate (expands/contracts with observed accuracy); monthly reflection artifact.

**Implements:** Learning / Dossier layer; memory artifact schema; trust ramp feedback loop; weekly review agent.

**Avoids:** Pitfall 4 (opaque memory — provenance surfaced in review UI), trust ramp (calibrated to accept-rate, bidirectional, not a fixed threshold).

**Research flag:** Needs research phase. Trust-ramp calibration strategy (post-hoc calibration vs. empirical per-category accept-rate) and dossier contradiction-detection approach are MEDIUM-confidence findings that warrant a planning spike.

---

### Phase 3: Companion Wake-Up — Dossier Maturation, Proactive Surfacing, Charter to Disagree

**Rationale:** The companion voice emerges only after the corpus is substantive enough to ground it truthfully (spec: ~month 3 for pattern observations). Phase 3 makes the companion proactive, surfaces the values-vs-behavior gap, and delivers grounded motivation from the user's own words. The charter to disagree requires the two separate memory stores designed in Phase 0/2 — Phase 3 is where that infrastructure becomes user-visible.

**Delivers:** Companion proactive surfacing (morning brief, evening reflection, "I noticed something"); charter to disagree + values-vs-behavior gap surfacing; grounded motivation (from user's own words/horizons); persona stability + referential continuity; notes knowledge graph + local semantic search.

**Implements:** Companion synthesis (LLM at review time, not in daily loop); values store + observed-behavior store gap computation; notes auto-linking via sqlite-vec.

**Avoids:** Pitfall 5 (anti-sycophancy calibration — grounded in computed gap from data), Pitfall 4 (memory synthesis quality — corpus now substantive enough).

**Research flag:** Needs research phase. Anti-sycophancy prompt engineering for small instruct-tuned models (overcoming RLHF agreeableness without abrasiveness) and pattern-detection synthesis design are MEDIUM-confidence with sparse prior art in the local-model + companion context specifically.

---

### Phase Ordering Rationale

- Phase 0 before Phase 1: the data model and dossier provenance schema are load-bearing for everything downstream. Wrong here = rewrite.
- Phase 1 before Phase 2: the learning engine needs overrides to route, and overrides only exist once the surface is live.
- Phase 2 before Phase 3: the companion's charter to disagree needs the values-vs-behavior gap computed from real accumulated data.
- GTD core ships before any companion features: the standalone GTD tool is the carry; depth layer earns its place.
- Capture is always model-free: a cross-phase constraint. Every phase must verify capture works with the model process killed.

### Research Flags

**Needs deeper research during planning:**
- **Phase 1:** Grammar-constrained decoding eval harness design; GBNF authoring per LLM verb; llama.cpp `response_format` bug workarounds; criterion-based cross-hardware benchmark runner.
- **Phase 2:** Trust-ramp calibration strategy; dossier contradiction-detection design; weekly review agent prompt + safety design.
- **Phase 3:** Anti-sycophancy prompt engineering for small instruct-tuned models; pattern-detection synthesis design; companion proactivity cadence and rationing mechanism.

**Standard patterns (skip research phase during planning):**
- **Phase 0:** Unified item model + op-log pattern is well-documented; Tauri 2 + SQLite + sqlx setup has established tutorials; dossier versioning follows standard event-sourcing patterns.
- **Phase 1 GTD lists/tickler:** Plain GTD list logic is deterministic and well-understood.

---

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | Core stack (Rust/Tauri 2/SQLite/async-openai) verified against official docs and current release versions. sqlite-vec vs. LanceDB is a day-one judgement call (spike recommended); both are well-characterized. |
| Features | HIGH (table stakes) / MEDIUM (companion differentiators) | GTD table stakes well-established from OmniFocus/Things/Todoist prior art. Companion differentiators are largely unprecedented as a fused product; confidence on what to build is high (spec-driven), confidence on exact UX is medium — the morning surface mock is the stated next artifact for validation. |
| Architecture | HIGH (structural patterns) / MEDIUM (CRDT-readiness tactics) | Deterministic harness + LLM boundary + op-log pattern are well-sourced. The "lay foundations without building sync" path is a judgement call verified against library docs but not a single canonical recipe. |
| Pitfalls | MEDIUM-HIGH | Grammar decoding, CRDT-readiness, and companion-harm findings are well-sourced (peer-reviewed, official issue trackers). Anti-sycophancy calibration and trust-ramp specifics are MEDIUM — general LLM alignment literature applied to the local-model context. |

**Overall confidence:** HIGH on stack, architecture, and phase structure. MEDIUM on companion-layer implementation specifics — those warrant planning spikes in Phases 2 and 3.

### Gaps to Address

- **sqlite-vec vs. LanceDB day-one choice:** Leans toward sqlite-vec for the single-file-backup benefit. Confirm during Phase 0 planning with a 30-minute spike — reversible early, harder after the embedding pipeline is built.
- **Morning surface mock (spec §9.1 "next artifact"):** The spec names the morning-surface mock + deviation-log interaction as the next artifact to validate. This is the highest-risk UX decision in the product. Phase 1 planning should treat this as a design deliverable before coding the surface engine.
- **Anti-sycophancy calibration for small local models:** The structural fix is clear (computed gap from data), but specific prompt techniques for overcoming RLHF agreeableness in 7–8B instruct-tuned models without abrasiveness are MEDIUM-confidence. Reserve a Phase 3 research spike.
- **Dossier review UX:** The spec describes the dossier as "co-edited" and "inspectable" but the exact UI for reviewing + correcting beliefs is unspecified. Load-bearing for trust; prototype early in Phase 2.
- **Third-party ingestion policy (spec §9.3):** Ingestion bridges are out of scope this milestone, but the retain/evaporate policy and third-party-consent constraint must be fully designed before Phase 3. This is a design artifact, not code.

---

## Sources

### Primary (HIGH confidence)
- `telos-product-spec.md` + `.planning/PROJECT.md` — canonical feature list, design principles, scope cut
- Tauri 2.10.1 official docs / `tauri-plugin-sql` 2.3.2 release — stack versions
- Loro 1.13.2 GitHub releases + Context7 `/loro-dev/loro` — CRDT capabilities
- llama.cpp grammars README + DeepWiki GBNF structured output — constrained decoding
- llama.cpp issue tracker #11988/#11847 — `response_format: json_schema` bugs on `/v1`
- Ink & Switch "Local-first software" essay — foundational local-first data model principles
- arXiv 2510.07925 — persistent memory / structured user profiles in LLM agents
- arXiv 2606.06054 — long-term-memory-induced sycophancy as documented failure mode
- arXiv 2603.07670 — memory mechanisms for autonomous LLM agents
- arXiv 2502.14969 + 2501.10868 — grammar-constrained decoding value-accuracy degradation
- Nature Machine Intelligence s42256-025-01093-9 + arXiv 2511.14972 — AI companion harms
- Microsoft Conductor blog 2026-05-14 — deterministic orchestration over agentic loops

### Secondary (MEDIUM confidence)
- Tauri vs Electron 2025/2026 benchmarks (raftlabs, bnowdev, tech-insider) — bundle/RAM figures
- CRDT comparison 2026 (pkgpulse, velt) — Loro/Automerge/Yjs trade-offs
- LanceDB vs sqlite-vec benchmarks (encore.dev, alexgarcia.xyz) — vector store sizing
- EmbeddingGemma MTEB results (developers.googleblog, huggingface) — embedding model selection
- GTD app feature analysis (saner.ai, The Sweet Setup, Inside OmniFocus) — table stakes
- AI journaling app comparison 2026 (mylifenote.ai) — companion feature landscape
- Local LLM hardware requirements 2026 (SitePoint) — cross-hardware memory sizing
- debugg.ai local-first 2025 — idempotent op envelope pattern
- Nyckel LLM calibration + ZenML trustworthy agent pattern — trust-ramp calibration

### Tertiary (LOW confidence — needs validation during implementation)
- cr-sqlite / SQLite-Sync CRDT-in-SQLite option — viable alternative worth a spike if relational-CRDT is preferred; not the recommended path
- MLX-backed server Apple-Silicon performance numbers — directionally correct; specific numbers need benchmark validation on target hardware

---
*Research completed: 2026-06-14*
*Ready for roadmap: yes*
