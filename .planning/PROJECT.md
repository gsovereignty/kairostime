# Kairostime

## What This Is

Kairostime is a local-first, sovereign daily companion that answers one question
well, every day, for life: **what should I do today — and why?** It is a GTD
engine (capture, clarify, organize, reflect, engage) fused with a companion layer
that learns who you are by watching what you actually do — especially the times
you override its suggestions and say *why*. Built for an individual who wants a
trustworthy thinking partner that runs on their own hardware and never sends the
model of them to the cloud in readable form.

## Core Value

The morning surface must reliably produce **2–3 qualitatively different day-shapes,
each carrying a truthful "why" (task → project → area → what you said matters),
and capture the one-sentence override** that feeds tomorrow's answer. If
everything else fails, this daily loop — surface, choose-or-override, learn — must
work. The override reason is the gold; the learning signal is what you did
instead, and why.

## Requirements

### Validated

<!-- Shipped and confirmed valuable. -->

(None yet — ship to validate)

### Active

<!-- Current scope. Building toward these. First-milestone cut: spec Phases 0–3,
daily/weekly/monthly rhythms. Quarterly/annual long-arc is explicitly Out of Scope. -->

**Capture**
- [ ] Brain-dump box that splits messy multi-item input into discrete items
- [ ] Natural-language parsing ("follow up next Monday" → `defer_until`)
- [ ] Append-only, immutable inbox fed by multiple dumb frontends (hotkey, share sheet, on-device voice)
- [ ] Capture never blocks on the model — offline always works

**Clarify**
- [ ] LLM classifies each item (actionable? next action? project? reference?) with one-tap accept/edit
- [ ] Confidence-gated auto-filing of the obvious; always ask on the risky/ambiguous
- [ ] "Filed automatically since last review" list with one-tap recategorize (trust guardrail)
- [ ] Router writes only derived items; original captures stay immutable

**Organize (GTD lists)**
- [ ] Core lists: Inbox, Next Actions, Projects, Waiting For, Someday/Maybe, Calendar, Reference
- [ ] Context (`@home`, `@computer`), energy, and time-required tags as surface filter dimensions
- [ ] Projects require a defined next action (no next action = stall the weekly review catches)
- [ ] Projects link up to areas/horizons so the daily "why" shows the full leverage chain

**Engage (the daily surface — the front door)**
- [ ] Morning surface: 2–3 qualitatively different day-shapes (deep-work, backlog, relationships, recovery)
- [ ] Each shape carries its "why": task → project → area → stated values
- [ ] Filtered by current context, time, and energy
- [ ] One-sentence override path ("doing X instead, because Y") — hard UX constraint, costs no more than a sentence

**Learn (the learning engine)**
- [ ] Route each override reason to the layer it informs (energy model, horizon weighting, missed dependency, values signal, failure-mode signal)
- [ ] Learning updates inspectable artifacts (dossier, weighting heuristics, few-shot exemplars) — never opaque weights
- [ ] User can read what the system thinks it learned and correct it
- [ ] Surface measurably improves over time as exemplars accumulate

**Reflect (AI-assisted reviews — the differentiator)**
- [ ] Agent-driven weekly review: surfaces stalled projects, orphaned/stale actions, aged-out Waiting-Fors, drift from horizons
- [ ] Daily journal with gentle nudge → weekly synthesis letter → monthly reflection, each a re-readable artifact

**Tickler**
- [ ] `defer_until` on any item; daily sweep resurfaces due items into the inbox
- [ ] Soft/reversible (tickler) kept distinct from hard landscape (calendar) — never conflated
- [ ] Rescues Someday/Maybe by tickling items back so nothing rots silently

**Notes**
- [ ] Long-form captures run the same clarify loop; buried commitments extracted, body filed as reference
- [ ] Auto-links to existing notes grow a knowledge graph from capture, not manual filing
- [ ] Local semantic search (embedding + local vector store), fully offline

**Companion / Advisor (the depth layer)**
- [ ] Structured multi-layer memory: stable traits · recurring patterns · current loads · explicit commitments
- [ ] Living dossier — a co-edited, portable, inspectable character sketch of the user
- [ ] Persona stability + referential continuity (recalls your past like a friend, not a search engine)
- [ ] Charter to disagree: names value/behavior gaps and avoidance; anti-sycophancy as a requirement, not a tone
- [ ] Stated values tracked separately from observed behavior so the gap can surface
- [ ] Grounded motivation (praemeditatio / view-from-above) drawn from the user's own words and horizons — never generic
- [ ] Proactive surfacing when reachable: morning brief, evening reflection, "I noticed something"

**Model harness (sharpened from spec §6)**
- [ ] Model-agnostic LLM layer: parse/clarify/route and embedding boundaries are swappable backends
- [ ] Experiment with different models across different hardware — run the same tasks against multiple models/machines and compare
- [ ] Grammar-constrained decoding for reliable parsing
- [ ] Graceful degradation to a plain GTD tool when no model is reachable

**Architecture / data**
- [ ] Unified data model: everything is an "item with a type" (task/note/project/reference/goal/fragment) — shared fields + type-specific
- [ ] One capture pipeline, one tickler, one search — branching only where it must
- [ ] CRDT/sync-ready data model from day one (desktop now; mobile + E2E-encrypted sync slot in later without a rewrite)
- [ ] Third-party consent: retain extracted commitments/decisions only; no durable archive of others' private messages

### Out of Scope

<!-- Explicit boundaries. Includes reasoning to prevent re-adding. -->

- Quarterly horizon review — long-arc rhythm; deferred past this milestone (spec Phase 4)
- Annual arc letter — yearly cadence; explicitly excluded per "no very-long-term things"
- Unique-ability hypothesis discovery — long-arc payoff requiring months of corpus (spec Phase 4)
- Scheduled larger-model (e.g. 70B) syntheses — only matters for quarterly/annual work (spec §6)
- Consented-remote depth model for syntheses — tied to the deferred long-arc syntheses; revisit before first annual letter
- Mobile app UI — desktop-first this milestone; data model is sync-ready so mobile is additive later
- E2E-encrypted sync relays / CRDT merge across devices — foundation laid in the data model, but multi-device sync not built this cut
- Live ingestion bridges (Telegram/WhatsApp) — open question (spec §9.3); not in first cut, capture frontends cover the core loop

## Context

- **Greenfield.** No existing code; the spec (`telos-product-spec.md`) is the source of truth and should be treated as a synthesis to iterate on, not a contract.
- **Local-first, sovereign, inspectable** is non-negotiable: the user's data and the model of them never leave their devices in readable form. "Learning" updates artifacts the user can read and correct.
- **The harness owns the loop; the LLM is called at decision points.** Deterministic code runs the machinery; the model is invoked for judgment with relevant context — never put in charge of the loop.
- **Curated absorption over total capture.** Logging everything knows you *worse*. Ingest widely; retain selectively. Total capture ages into a liability.
- **Useful day one, compounds for life.** Plain GTD value immediately carries the product while the depth layer earns trust over weeks/months.
- The spec's stated "next artifact" is the morning-surface mock + deviation-log interaction (§9.1) — the one screen everything else is infrastructure for.

## Constraints

- **Privacy**: Model-of-user and personal data never leave the user's devices in readable form — On-device generation/embedding by default; any remote use requires explicit consent + redaction (deferred this milestone).
- **Tech stack**: Stack-agnostic pending research — Spec deliberately does not commit; research recommends a 2025 local-first + on-device-LLM stack for approval.
- **Platform**: Desktop-first; data model CRDT/sync-ready — Mobile + sync are later milestones, but the data model must not require a rewrite to add them.
- **AI**: Model-agnostic, hardware-aware, experiment-friendly — Must support swapping parse/clarify/route + embedding backends and benchmarking across models and machines.
- **UX**: Override path ≤ one sentence — A hard constraint; anything more starves the learning engine.
- **Data integrity**: Original captures immutable; router writes only derived items — Trust guardrail; auto-filed items always one-tap recategorizable.
- **Anti-pattern guardrails**: anti-sycophancy, no motivational slop, system-as-procrastination, dependency, self-model drift, panopticon cost, third-party consent, lock-in — Designed against per spec §7; open-format, portable, user-owned artifacts.

## Key Decisions

<!-- Decisions that constrain future work. Add throughout project lifecycle. -->

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| First milestone = spec Phases 0–3 (daily/weekly/monthly rhythms), excluding Phase 4 | User wants the first cut as detailed as possible but without very-long-term (quarterly/yearly) features | — Pending |
| Model-agnostic, hardware-aware LLM harness (not one committed model) | User needs to experiment with different models, especially on different hardware; sharpens spec §6's "decide deliberately" | — Pending |
| Desktop-first, data model CRDT/sync-ready | Get the core loop working without the cost of mobile + sync now, while keeping mobile additive later | — Pending |
| Research recommends the tech stack for approval | Spec is deliberately stack-agnostic; pick a current local-first + on-device-LLM stack with rationale | — Pending |
| Companion/depth layer is in-scope this milestone | "As detailed as possible" includes Phase 3 (dossier, pattern detection, proactive surfacing) | — Pending |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition** (via `/gsd-transition`):
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone** (via `/gsd-complete-milestone`):
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-06-14 after initialization*
