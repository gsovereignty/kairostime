# Roadmap: Kairostime

## Overview

Kairostime is built dependency-first: a deterministic, CRDT-ready substrate is laid before any model touches the schema, the single swappable LLM boundary is stood up before any model-using feature, the GTD core ships as a fully useful offline tool (the "carry") before the daily surface earns its place, and the override-learning loop and companion depth come last because they consume the surface's output and need weeks of accumulated corpus. The journey: lock the store and the model-free capture/tickler/journal (Phase 0) → stand up the model harness with grammar-constrained decoding and a value-accuracy eval set (Phase 1) → clarify/organize the inbox into the seven GTD lists with offline-graceful degradation (Phase 2) → ship the morning surface with its truthful "why" and one-sentence override (Phase 3) → close the loop by routing overrides into inspectable artifacts and AI-assisted reviews (Phase 4) → wake the companion: dossier maturation, charter to disagree, proactive surfacing, and the notes knowledge graph (Phase 5).

## Phases

**Phase Numbering:**

- Integer phases (1, 2, 3): Planned milestone work
- Decimal phases (2.1, 2.2): Urgent insertions (marked with INSERTED)

Decimal phases appear between their surrounding integers in numeric order.

- [ ] **Phase 0: Deterministic Foundation** - Unified CRDT-ready item store, model-free capture pipeline, tickler sweep, and the silent journal/dossier substrate seed
- [x] **Phase 1: Model Harness** - Single swappable OpenAI-compatible LLM boundary with grammar-constrained decoding, cross-hardware benchmarking, value-accuracy eval gate, and graceful degradation (completed 2026-06-16)
- [ ] **Phase 1.1: In-App Model Management & Live Benchmarking** (INSERTED) - Runtime model fetch/swap with provenance-checked downloads, in-app benchmarking → measured eval floors, and the live confirmation of MODEL-02/04/06
- [ ] **Phase 2: Clarify & Organize** - Model-driven inbox clarification, confidence-gated auto-filing with trust guardrail, the seven GTD lists as views, tagging, and offline semantic note search
- [ ] **Phase 3: The Daily Surface** - The front door: 2-3 qualitatively different day-shapes with their leverage-chain "why", context/time/energy filtering, and the one-sentence override
- [ ] **Phase 4: Learning Engine & Reviews** - Override-reason routing into inspectable artifacts, a correctable learning view, trust-ramp calibration, and AI-assisted weekly/monthly reviews
- [ ] **Phase 5: Companion Wake-Up** - Mature dossier, charter to disagree values-vs-behavior gap, grounded proactive surfacing, persona continuity, and the notes knowledge graph

## Phase Details

### Phase 0: Deterministic Foundation

**Goal**: A correct, sync-ready unified item store with a model-free capture/tickler loop and a silent corpus-generating substrate, so every downstream feature builds on a schema that never needs a rewrite.
**Mode:** mvp
**Depends on**: Nothing (first phase)
**Requirements**: DATA-01, DATA-02, DATA-03, DATA-04, DATA-05, DATA-06, DATA-07, CAP-03, CAP-04, CAP-05, TICK-01, TICK-02, TICK-03, TICK-04, REFL-02
**Success Criteria** (what must be TRUE):

  1. User can capture a thought via global hotkey or on-device voice and it lands instantly in a single append-only inbox, even with the model process killed (offline-always, original capture immutable)
  2. User can set `defer_until` on any item; a daily sweep resurfaces due items into the inbox, with soft tickler defers shown visibly distinct from the hard calendar and Someday/Maybe items tickled back so nothing rots silently
  3. Every record is stored as a typed item with client-generated UUIDs, soft-delete tombstones only, and all mutations written to an append-only (actor, counter) op log folded into materialized views; GTD lists are queries over this store, not separate tables
  4. Memory beliefs carry provenance (timestamp + source signal) and a documented retain/evaporate retention policy governs what is kept, with the daily journal prompting gently and storing each entry as a re-readable artifact

**Plans**: 4 plansPlans:
**Wave 1**

- [x] 00-01-PLAN.md — Walking Skeleton: scaffold + CRDT-ready op-log store + quick-text capture → shadcn inbox (DATA-01..05, CAP-03/04)

**Wave 2** *(blocked on Wave 1 completion)*

- [x] 00-02-PLAN.md — Capture frontends: global-hotkey popup + on-device voice verbatim transcript (CAP-05)

**Wave 3** *(blocked on Wave 2 completion)*

- [x] 00-03-PLAN.md — Tickler: defer_until + deterministic silent sweep + soft-vs-hard-calendar distinction + Someday tickled back (TICK-01..04)

**Wave 4** *(blocked on Wave 3 completion)*

- [x] 00-04-PLAN.md — Journal + substrate seed: rotating gentle prompts, re-readable entries, provenance/values-vs-behavior schema + retention policy (REFL-02, DATA-06/07)

### Phase 1: Model Harness

**Goal**: A single swappable model backend behind an OpenAI-compatible boundary that produces structurally valid, value-accurate output, runs on-device by default, can be benchmarked across hardware, and degrades gracefully to plain GTD when absent.
**Mode:** mvp
**Depends on**: Phase 0
**Requirements**: MODEL-01, MODEL-02, MODEL-03, MODEL-04, MODEL-05, MODEL-06
**Success Criteria** (what must be TRUE):

  1. All parse/clarify/route/embed calls route through one config-selected backend behind an OpenAI-compatible boundary, with backends interchangeable by configuration alone
  2. Structured model outputs are grammar/JSON-schema-constrained, and a held-out eval set measures value accuracy (not just parse rate) and gates adoption of any candidate model
  3. User can run the same tasks against different models on different hardware and compare results via a benchmark/eval runner
  4. All generation and embedding run on-device by default (the model of the user never leaves the device in readable form), and when no model is reachable the app degrades gracefully to a plain GTD tool

**Plans**: 6 plans
Plans:

**Wave 1**

- [x] 01-01-PLAN.md — The swappable boundary: LlmBackend trait + config + async-openai impl + stub; full llm/ skeleton (MODEL-01/03)

**Wave 2** *(blocked on Wave 1)*

- [x] 01-02-PLAN.md — Parse verb: GBNF + schema + jsonschema backstop + gold fixtures + value-accuracy scorer (MODEL-03/04)
- [x] 01-03-PLAN.md — Embedding: migration 0004 vec0@512 + dim-asserted embed verb + derived-only one-shot backfill (MODEL-06)

**Wave 3** *(blocked on Wave 2)*

- [x] 01-04-PLAN.md — Eval gate (floor + no-regression) + clarify/route verb + report + clap benchmark CLI (MODEL-02/04)
- [x] 01-05-PLAN.md — Graceful degradation: availability transition event + model-killed exit check + quiet shadcn indicator (MODEL-05)

**Wave 4** *(blocked on Wave 3)*

- [x] 01-06-PLAN.md — Package + bundled-runtime legitimacy gate: 4 crates verified + llama-server `b9664` pinned/checksummed (provenance in 01-06-PROVENANCE.md). Live eval/baseline-floors/backfill/benchmark RE-SCOPED to Phase 1.1 (in-app, dynamic)

### Phase 01.1: In-App Model Management & Live Benchmarking (INSERTED)

**Goal**: The app fetches, swaps, and benchmarks on-device models at runtime — model selection is a live product capability, not a build-time pin. The bundled `llama-server` sidecar (or in-process runtime) is managed by the app; weights are fetched dynamically with provenance + checksum verification (recompute-and-compare against the pins recorded in Phase 1's `01-06-PROVENANCE.md`); the active model is swappable behind the existing OpenAI-compatible boundary without a rebuild; and benchmarking runs from within the application against the live, swappable model. This is where MODEL-02/04/06 get their LIVE confirmation (Phase 1 shipped the model-free mechanisms; this phase proves them against a real on-device model).
**Depends on**: Phase 1
**Requirements**: MODEL-07, MODEL-08, MODEL-09
**Success Criteria** (what must be TRUE):

  1. The app fetches model weights on-device at runtime (first-run or user-initiated), verifying each download's checksum/provenance against pinned values before use; nothing is statically bundled and no weights leave the device
  2. The user can change the active model at runtime — the new model is served behind the same OpenAI-compatible boundary with no rebuild, and the existing value-accuracy eval gate (floor + no-regression) decides per-verb adoption of any newly selected model
  3. Benchmarking runs from within the application: the user can run the eval/benchmark against the live, swappable model and read a measured value-accuracy baseline + cross-hardware comparison rows (latency, parse-validity, value-accuracy, peak memory, time-to-first-token) — the measured floors are written into `PLACEHOLDER_FLOORS`, replacing the Phase 1 placeholders
  4. The live on-device embedding backfill writes dim-512 derived-only vectors leaving source captures + op_log byte-identical, and capture still works with the model runtime killed (standing exit check holds)

**Plans**: 4 plans

Plans:

**Wave 1**

- [ ] 01.1-01-PLAN.md — Bundled sidecar lifecycle: externalBin + lazy spawn/health-poll/kill + availability fold + config default flip to bundled llama-server; notarization human-verify gate (MODEL-08)

**Wave 2** *(blocked on Wave 1)*

- [ ] 01.1-02-PLAN.md — Runtime weight fetch: streaming sha256 verify-before-use + atomic-rename + curated-model pin allow-list + custom add-by-repo-id + quiet download progress (MODEL-07)

**Wave 3** *(blocked on Wave 1)*

- [ ] 01.1-03-PLAN.md — Promote eval engine to run_eval() lib fn; calibrate PLACEHOLDER_FLOORS from a live Qwen2.5-7B run; live derived-only dim-512 backfill + model-killed capture exit check (MODEL-09/04/06/02)

**Wave 4** *(blocked on Waves 2 + 3)*

- [ ] 01.1-04-PLAN.md — manager.rs switch pipeline (ensure-weights → restart → run_eval → gate → persist) + Tauri command surface + Models settings panel + live fetch/switch/gate-on-switch verify (MODEL-08/09)

### Phase 2: Clarify & Organize

**Goal**: The inbox becomes managed GTD: messy dumps split into discrete items, items classified with one-tap accept/edit, the obvious auto-filed behind a trust guardrail, and all seven lists usable, tagged, and searchable offline.
**Mode:** mvp
**Depends on**: Phase 1
**Requirements**: CAP-01, CAP-02, CLAR-01, CLAR-02, CLAR-03, CLAR-04, ORG-01, ORG-02, ORG-03, ORG-04, NOTE-01, NOTE-03
**Success Criteria** (what must be TRUE):

  1. User can brain-dump messy multi-item text into one box and have it split into discrete items, with natural-language dates parsed (e.g. "follow up next Monday" -> `defer_until`)
  2. The model classifies each inbox item with one-tap accept/edit; obvious items auto-file above a confidence threshold while risky/ambiguous items always ask, and the router writes only derived items (original capture never mutated)
  3. A "filed automatically since last review" list lets the user one-tap recategorize anything, and long-form notes run the same clarify loop (buried commitments extracted as next actions, body filed as reference)
  4. User can view and manage all seven core lists (Inbox, Next Actions, Projects, Waiting For, Someday/Maybe, Calendar, Reference), tag items with context/energy/time-required, and a project without a defined next action is flagged as a stall; projects link up to areas/horizons
  5. User can run local semantic search over notes (embedding + local vector store), fully offline

**Plans**: TBD
**UI hint**: yes

### Phase 3: The Daily Surface

**Goal**: The front door works: each morning produces 2-3 qualitatively different day-shapes, each carrying a truthful leverage-chain "why", filtered by the user's context/time/energy, with override costing no more than one sentence.
**Mode:** mvp
**Depends on**: Phase 2
**Requirements**: SURF-01, SURF-02, SURF-03, SURF-04, SURF-05
**Success Criteria** (what must be TRUE):

  1. Each morning the surface presents 2-3 qualitatively different day-shapes (e.g. deep-work, clear-the-backlog, relationships, recovery)
  2. Each day-shape carries its "why": the full leverage chain task -> project -> area -> what the user said matters
  3. The surface is filtered by current context, available time, and energy
  4. User can override in one sentence ("doing X instead, because Y") and never pays more than a sentence; the chosen option or the override with its reason is recorded as the day's signal

**Plans**: TBD
**UI hint**: yes

### Phase 4: Learning Engine & Reviews

**Goal**: The override-learning loop closes: each override reason is routed into inspectable, correctable artifacts that measurably improve tomorrow's surface, the trust ramp calibrates to real accept-rate, and AI-assisted weekly/monthly reviews surface drift from the accumulated corpus.
**Mode:** mvp
**Depends on**: Phase 3
**Requirements**: LEARN-01, LEARN-02, LEARN-03, LEARN-04, LEARN-05, REFL-01, REFL-03, REFL-04
**Success Criteria** (what must be TRUE):

  1. Each override reason is routed to the layer it informs (energy model, horizon weighting, missed dependency -> Waiting For, values signal, failure-mode signal), updating inspectable structured artifacts (dossier, weighting heuristics, few-shot exemplars) and never opaque weights
  2. User can read what the system thinks it learned and correct it; past override exemplars feed back into the surface prompt so the surface measurably improves over time
  3. Confidence-gated auto-routing expands or contracts based on the real observed accept/recategorize rate
  4. An agent-driven weekly review surfaces stalled projects, orphaned/stale actions, aged-out Waiting-Fors, and drift from horizons
  5. A weekly synthesis letter and a monthly reflection artifact are generated from the corpus as re-readable artifacts

**Plans**: TBD
**UI hint**: yes

### Phase 5: Companion Wake-Up

**Goal**: The companion voice emerges, grounded in a now-substantive corpus: a mature inspectable dossier, the charter to disagree from a computed values-vs-behavior gap, grounded proactive surfacing, persona continuity, and a knowledge graph that grows from capture.
**Mode:** mvp
**Depends on**: Phase 4
**Requirements**: COMP-01, COMP-02, COMP-03, COMP-04, COMP-05, COMP-06, COMP-07, NOTE-02
**Success Criteria** (what must be TRUE):

  1. The companion maintains structured multi-layer memory (stable traits, recurring patterns, current loads, explicit commitments) as a portable, inspectable, user-correctable living dossier
  2. Stated values are stored separately from observed behavior so the gap is computed and surfaced, and the companion has a charter to disagree — naming value/behavior gaps and avoidance grounded in that computed gap and the user's own words (anti-sycophancy by construction)
  3. The companion surfaces proactively when reachable (morning brief, evening reflection, "I noticed something") with motivation framings drawn from the user's own words and horizons, never generic generated sentiment
  4. The companion recalls the user's past with referential continuity and a stable persona (not a search engine)
  5. Notes auto-link to related existing notes, growing a knowledge graph from capture rather than manual filing

**Plans**: TBD
**UI hint**: yes

## Progress

**Execution Order:**
Phases execute in numeric order: 0 → 1 → 2 → 3 → 4 → 5

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 0. Deterministic Foundation | 4/4 | Complete | 2026-06-15 |
| 1. Model Harness | 6/6 | Complete    | 2026-06-16 |
| 1.1 In-App Model Management & Live Benchmarking | 0/4 | Planned | - |
| 2. Clarify & Organize | 0/TBD | Not started | - |
| 3. The Daily Surface | 0/TBD | Not started | - |
| 4. Learning Engine & Reviews | 0/TBD | Not started | - |
| 5. Companion Wake-Up | 0/TBD | Not started | - |
