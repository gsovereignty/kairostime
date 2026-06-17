# Requirements: Kairostime

**Defined:** 2026-06-14
**Core Value:** The morning surface reliably produces 2–3 qualitatively different day-shapes, each with a truthful "why" (task → project → area → stated values), and captures the one-sentence override that feeds tomorrow's answer.

## v1 Requirements

Requirements for the first milestone (spec Phases 0–3, daily/weekly/monthly rhythms). Each maps to roadmap phases.

### Data & Architecture

- [x] **DATA-01**: Every record is an "item with a type" (task / note / project / reference / goal / fragment) sharing common fields (id, type, status, created, source, project link, `defer_until`) plus a type-specific payload
- [x] **DATA-02**: Items use client-generated stable UUIDs (never autoincrement) so the model is sync-ready
- [x] **DATA-03**: Deletes are soft (tombstones only); no record is hard-deleted from a synced table
- [x] **DATA-04**: All mutations are written to an append-only, idempotent op log stamped with (actor, counter) and folded into materialized views
- [x] **DATA-05**: GTD lists are views/queries over the unified item store, not separate tables
- [x] **DATA-06**: Memory beliefs and derived facts carry provenance (timestamp + source signal) so they can be corrected
- [x] **DATA-07**: A documented retain/evaporate retention policy governs what is kept vs discarded (curated absorption, not total capture)

### Capture

- [ ] **CAP-01**: User can brain-dump messy multi-item text into one box and have it split into discrete items
- [ ] **CAP-02**: Natural-language input is parsed (e.g. "follow up next Monday" → `defer_until`)
- [x] **CAP-03**: All captures land in a single append-only inbox; original captures are immutable
- [x] **CAP-04**: Capture works fully offline and never blocks on the model (verified with the model process killed)
- [ ] **CAP-05**: User can capture via at least a global hotkey and an on-device voice frontend

### Clarify

- [ ] **CLAR-01**: The model classifies each inbox item (actionable? next action? project? reference?) and the user can one-tap accept or edit
- [ ] **CLAR-02**: Obvious items auto-file (date+time → calendar; clear action → context list; note → reference) above a confidence threshold; risky/ambiguous items always ask
- [ ] **CLAR-03**: The router writes only derived items; it never mutates the original capture
- [ ] **CLAR-04**: A "filed automatically since last review" list lets the user one-tap recategorize anything

### Organize (GTD lists)

- [ ] **ORG-01**: User can view and manage the seven core lists: Inbox, Next Actions, Projects, Waiting For, Someday/Maybe, Calendar, Reference
- [ ] **ORG-02**: User can tag items with context (`@home`, `@computer`, …), energy, and time-required
- [ ] **ORG-03**: A project without a defined next action is flagged as a stall the weekly review catches
- [ ] **ORG-04**: Projects link up to areas/horizons so the daily "why" can show the full leverage chain

### Engage (the daily surface)

- [ ] **SURF-01**: Each morning, the surface presents 2–3 qualitatively different day-shapes (e.g. deep-work, clear-the-backlog, relationships, recovery)
- [ ] **SURF-02**: Each day-shape carries its "why": task → project → area → what the user said matters
- [ ] **SURF-03**: The surface is filtered by current context, available time, and energy
- [ ] **SURF-04**: The user can override in one sentence ("doing X instead, because Y") — never costing more than a sentence
- [ ] **SURF-05**: The chosen option or the override (with its reason) is recorded as the day's signal

### Model Harness

- [x] **MODEL-01**: All parse/clarify/route/embed calls go through a single swappable backend behind an OpenAI-compatible boundary (config selects the backend)
- [x] **MODEL-02**: User can run the same parse/clarify/route tasks against different models on different hardware and compare results (a benchmark/eval runner)
- [x] **MODEL-03**: Structured model outputs use grammar/JSON-schema-constrained decoding
- [x] **MODEL-04**: A held-out eval set measures value accuracy (not just parse rate) and gates adoption of any candidate model
- [x] **MODEL-05**: When no model is reachable, the app degrades gracefully to a plain GTD tool
- [x] **MODEL-06**: All generation and embedding run on-device by default; the model of the user never leaves the device in readable form
- [ ] **MODEL-07**: The app fetches model weights on-device at runtime (first-run or user-initiated), verifying each download against pinned checksums/provenance before use; nothing is statically bundled and no weights leave the device
- [ ] **MODEL-08**: The user can change the active model at runtime; the new model is served behind the same OpenAI-compatible boundary with no rebuild, and the value-accuracy eval gate (floor + no-regression) decides per-verb adoption
- [ ] **MODEL-09**: Benchmarking runs from within the application against the live, swappable model, producing a measured value-accuracy baseline + cross-hardware comparison rows (latency, parse-validity, value-accuracy, peak memory, time-to-first-token)

### Tickler

- [x] **TICK-01**: User can set `defer_until` on any item
- [x] **TICK-02**: A daily sweep resurfaces due deferred items into the inbox
- [x] **TICK-03**: Soft/reversible defers (tickler) are kept visibly distinct from the hard calendar landscape
- [x] **TICK-04**: Someday/Maybe items can be tickled back so nothing rots silently

### Notes

- [ ] **NOTE-01**: Long-form notes run the same clarify loop — buried commitments are extracted into next actions, the body filed as reference
- [ ] **NOTE-02**: Notes auto-link to related existing notes, growing a knowledge graph from capture (not manual filing)
- [ ] **NOTE-03**: User can run local semantic search over notes (embedding + local vector store), fully offline

### Reflect (AI-assisted reviews)

- [ ] **REFL-01**: An agent-driven weekly review surfaces stalled projects, orphaned/stale actions, aged-out Waiting-Fors, and drift from horizons
- [x] **REFL-02**: A daily journal prompts gently and stores each entry as a re-readable artifact
- [ ] **REFL-03**: A weekly synthesis letter is generated from the week's corpus
- [ ] **REFL-04**: A monthly reflection artifact is generated from the month's corpus

### Learn (the learning engine)

- [ ] **LEARN-01**: Each override reason is routed to the layer it informs (energy model, horizon weighting, missed dependency → Waiting For, values signal, failure-mode signal)
- [ ] **LEARN-02**: Learning updates inspectable structured artifacts — dossier, weighting heuristics, few-shot exemplars — never opaque weights
- [ ] **LEARN-03**: The user can read what the system thinks it learned and correct it
- [ ] **LEARN-04**: Past override exemplars are fed back into the surface prompt so the surface measurably improves over time
- [ ] **LEARN-05**: Confidence-gated auto-routing expands or contracts based on the real observed accept/recategorize rate

### Companion / Advisor (depth layer)

- [ ] **COMP-01**: The companion maintains structured multi-layer memory: stable traits · recurring patterns · current loads · explicit commitments
- [ ] **COMP-02**: A living dossier (co-edited character sketch) is portable, inspectable, and user-correctable
- [ ] **COMP-03**: Stated values are stored separately from observed behavior so the gap between them can be computed and surfaced
- [ ] **COMP-04**: The companion has a charter to disagree — it names value/behavior gaps and avoidance, grounded in the computed gap and the user's own words (anti-sycophancy by construction)
- [ ] **COMP-05**: Motivation framings (praemeditatio / view-from-above) are drawn from the user's own words and horizons — never generic generated sentiment
- [ ] **COMP-06**: The companion surfaces proactively when reachable: morning brief, evening reflection, "I noticed something"
- [ ] **COMP-07**: The companion recalls the user's past with referential continuity and a stable persona (not a search engine)

## v2 Requirements

Deferred to a future milestone. Tracked but not in this roadmap.

### Long Arc

- **ARC-01**: Quarterly horizon review
- **ARC-02**: Annual arc letter
- **ARC-03**: Unique-ability hypothesis discovery (quarterly, co-refined)
- **ARC-04**: Scheduled larger-model (e.g. 70B quantized) syntheses for rare quarterly/annual work
- **ARC-05**: Consented, redacted remote depth model for syntheses (with explicit consent)

### Multi-Device

- **SYNC-01**: Mobile app UI
- **SYNC-02**: Multi-device end-to-end-encrypted sync (relays store only unreadable blobs)
- **SYNC-03**: CRDT merge engine reconciling offline edits across devices

### Ingestion

- **INGEST-01**: Curated ingested streams (Telegram/WhatsApp via local bridge/export) running the same clarify loop
- **INGEST-02**: Third-party extract-and-discard pipeline (retain commitments/decisions only)

## Out of Scope

Explicitly excluded. Documented to prevent scope creep.

| Feature | Reason |
|---------|--------|
| Quarterly/annual long-arc rhythms (ARC-*) | "No very-long-term things" — deferred to a later milestone (spec Phase 4) |
| Larger-model / remote depth syntheses | Only matters for quarterly/annual work; daily work stays on-device (spec §6) |
| Mobile UI + multi-device sync (SYNC-*) | Desktop-first this milestone; data model is sync-ready so these are additive later |
| Live ingestion bridges (INGEST-*) | Retain/evaporate + consent policy unresolved (spec §9.3); capture frontends cover the core loop |
| Cloud storage of readable user data | Violates the local-first, sovereign, inspectable principle |
| LLM driving the application loop | Architectural rule: the harness owns the loop; the model is called only at decision points |
| Total/indiscriminate capture | Curated absorption over total capture — logging everything knows you worse (spec §3.4) |

## Traceability

Which phases cover which requirements. Updated during roadmap creation.

| Requirement | Phase | Status |
|-------------|-------|--------|
| DATA-01 | Phase 0 | Complete (00-01) |
| DATA-02 | Phase 0 | Complete (00-01) |
| DATA-03 | Phase 0 | Complete (00-01) |
| DATA-04 | Phase 0 | Complete (00-01) |
| DATA-05 | Phase 0 | Complete (00-01) |
| DATA-06 | Phase 0 | Complete (00-04) |
| DATA-07 | Phase 0 | Complete (00-04) |
| CAP-03 | Phase 0 | Complete (00-01) |
| CAP-04 | Phase 0 | Complete (00-01) |
| CAP-05 | Phase 0 | Pending |
| TICK-01 | Phase 0 | Complete |
| TICK-02 | Phase 0 | Complete |
| TICK-03 | Phase 0 | Complete |
| TICK-04 | Phase 0 | Complete |
| REFL-02 | Phase 0 | Complete (00-04) |
| MODEL-01 | Phase 1 | Complete |
| MODEL-02 | Phase 1 | Complete (01-04) |
| MODEL-03 | Phase 1 | Complete (01-02) |
| MODEL-04 | Phase 1 | Complete (01-02) |
| MODEL-05 | Phase 1 | Complete (01-05) |
| MODEL-06 | Phase 1 | Complete (01-03) |
| MODEL-07 | Phase 1.1 | Pending |
| MODEL-08 | Phase 1.1 | Pending |
| MODEL-09 | Phase 1.1 | Pending |
| CAP-01 | Phase 2 | Pending |
| CAP-02 | Phase 2 | Pending |
| CLAR-01 | Phase 2 | Pending |
| CLAR-02 | Phase 2 | Pending |
| CLAR-03 | Phase 2 | Pending |
| CLAR-04 | Phase 2 | Pending |
| ORG-01 | Phase 2 | Pending |
| ORG-02 | Phase 2 | Pending |
| ORG-03 | Phase 2 | Pending |
| ORG-04 | Phase 2 | Pending |
| NOTE-01 | Phase 2 | Pending |
| NOTE-03 | Phase 2 | Pending |
| SURF-01 | Phase 3 | Pending |
| SURF-02 | Phase 3 | Pending |
| SURF-03 | Phase 3 | Pending |
| SURF-04 | Phase 3 | Pending |
| SURF-05 | Phase 3 | Pending |
| LEARN-01 | Phase 4 | Pending |
| LEARN-02 | Phase 4 | Pending |
| LEARN-03 | Phase 4 | Pending |
| LEARN-04 | Phase 4 | Pending |
| LEARN-05 | Phase 4 | Pending |
| REFL-01 | Phase 4 | Pending |
| REFL-03 | Phase 4 | Pending |
| REFL-04 | Phase 4 | Pending |
| COMP-01 | Phase 5 | Pending |
| COMP-02 | Phase 5 | Pending |
| COMP-03 | Phase 5 | Pending |
| COMP-04 | Phase 5 | Pending |
| COMP-05 | Phase 5 | Pending |
| COMP-06 | Phase 5 | Pending |
| COMP-07 | Phase 5 | Pending |
| NOTE-02 | Phase 5 | Pending |

**Coverage:**

- v1 requirements: 54 total (the header's "47" undercounted; the enumerated list above contains 54 — DATA 7, CAP 5, CLAR 4, ORG 4, SURF 5, MODEL 6, TICK 4, NOTE 3, REFL 4, LEARN 5, COMP 7)
- Mapped to phases: 54 ✓
- Unmapped: 0 ✓

**By phase:** Phase 0 = 15 · Phase 1 = 6 · Phase 2 = 12 · Phase 3 = 5 · Phase 4 = 8 · Phase 5 = 8 (15 + 6 + 12 + 5 + 8 + 8 = 54)

---
*Requirements defined: 2026-06-14*
*Last updated: 2026-06-14 after roadmap creation*
