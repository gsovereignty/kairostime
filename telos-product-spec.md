# Kairostime — Product Spec

> *Working codename. “Kairos” = the Greek for the opportune, decisive moment — fits the daily “what should I do today?” question. Replace freely.*

**Version:** 0.1 (draft) · **Status:** pre-implementation
**One-liner:** A local-first companion that answers one question well, every day, for life: *what should I do today, and why?*

-----

## 1. The spine

The whole product exists to answer one question well — and to get better at it by watching how you actually live:

> **What should I do today — and why?**

The answer has three requirements, each a layer of the system:

|The system must know…                |…which requires                  |
|-------------------------------------|---------------------------------|
|**what’s possible** (commitments, tasks, projects)|a GTD engine        |
|**what matters** (goals, values, the shape of your life)|horizons + a living model of you|
|**who you are** (patterns, energy, unique ability)|a companion layer that compounds|

GTD is the substrate, not the product. The companion isn’t a bolted-on chatbot — it’s what makes the “why” true rather than generic.

-----

## 2. The core loop

One daily loop, with a bidirectional feedback step at its heart:

```
  1. SURFACE — morning: 2–3 qualitatively different shapes for the day, each with its "why"
        │
   2a. CHOOSE an option  ──or──  2b. OVERRIDE: "doing X instead, because Y"
        │
  3. LEARN — route the choice, especially the "because Y", into the structured model of you
        │
  4. CAPTURE / CLARIFY / ORGANIZE (continuous) — everything you feed it fuels tomorrow's surface
```

The **override reason is the gold** — preference data about your own life, a byproduct of living, that nothing else can extract. The primary learning signal isn’t what the system suggested; it’s what you did instead, and why.

-----

## 3. Design principles

1. **One question, many layers.** A feature justifies itself by improving the daily answer or the model behind it. Otherwise, cut it.
2. **Options, not an answer.** 2–3 *qualitatively different* day-shapes respect autonomy, hedge model uncertainty, and make your choice a clean signal.
3. **The friend who tells you the hard thing.** Anti-sycophancy is a requirement, not a tone. Stated values are tracked separately from observed behavior so the gap can surface.
4. **Curated absorption over total capture.** Logging everything knows you *worse*. Ingest widely; *retain* selectively.
5. **Local-first, sovereign, inspectable.** Your data and the model of you never leave your devices readable. “Learning” updates artifacts you can read and correct — never an opaque weight.
6. **Useful day one, compounds for life.** Plain GTD value immediately; the depth layer earns trust over months.
7. **The harness owns the loop; the LLM is called at decision points.** Deterministic code runs the machinery; the model is invoked for judgment with the relevant context — never put in charge of the loop.

-----

## 4. Feature areas

### 4.1 Capture — *get it out of your head in one move*
Brain-dump box (LLM splits messy multi-item input). Natural-language parsing (“follow up next Monday” → `defer_until`). Grammar-constrained decoding for reliable parsing. Multiple dumb frontends (hotkey, share sheet, on-device voice) → one append-only inbox. Offline always works — capture never blocks on the model. Curated ingested streams (Telegram/WhatsApp via local bridge/export, on-device) run the same clarify loop; the rest evaporates (see §7).

### 4.2 Clarify — *model proposes, you dispose*
LLM classifies each item (actionable? next action? project? reference?) with one-tap accept/edit. Auto-file the obvious (date+time → calendar; clear action → context list; note → reference); always ask on the risky stuff (multi-step, ambiguous, no context), gated by a confidence threshold. A “filed automatically since last review” list with one-tap recategorize is the trust guardrail; original captures are immutable, the router only writes *derived* items.

### 4.3 Organize — *the GTD lists*
Core lists: **Inbox, Next Actions, Projects, Waiting For, Someday/Maybe, Calendar, Reference.** Context (`@home`, `@computer`), **energy**, and **time-required** tags are the dimensions the daily surface filters on. Projects must have a defined next action (no next action = a stall the weekly review catches) and link up to areas/horizons so the daily “why” shows the full leverage chain.

### 4.4 Engage — *the daily surface (the front door)*
Morning surface: 2–3 qualitatively different day-shapes (deep-work, clear-the-backlog, relationships, recovery); tasks follow the mode. Each carries its **“why”**: *task → project → area → what you said matters.* Filtered by current context, time, and energy. **The override path is one sentence** — “doing X instead, because Y.” Costing more than a sentence starves the learning engine; this is a hard UX constraint.

### 4.5 Reflect — *AI-assisted reviews (the differentiator)*
Agent-driven weekly review as ritual: surfaces stalled projects, orphaned/stale actions, aged-out Waiting-Fors, and drift from horizons. Reflection rhythms outward: daily journal (gentle nudge) → weekly synthesis letter → quarterly horizon review → annual arc letter — each a re-readable artifact feeding the substrate.

### 4.6 Tickler — *43 folders, digitized*
`defer_until` on **any** item; a daily sweep resurfaces due items into the inbox. Distinct from the calendar: soft/reversible (tickler) vs. hard landscape (calendar) — never conflated. Rescues Someday/Maybe by tickling items back so nothing rots silently.

### 4.7 Notes — *replaces your notes app*
Long-form captures run the same clarify loop: buried commitments are extracted into next actions, the body filed as reference. Auto-links to existing notes grow a knowledge graph from capture, not manual filing. Local semantic search (embedding + local vector store), fully offline.

### 4.8 Companion / Advisor — *the depth layer*
Runs from day one but stays quiet for weeks while building substrate; observations around month three, genuine advisor by month twelve.
- **Structured multi-layer memory** (not embedding soup): stable traits · recurring patterns · current loads · explicit commitments.
- **Living dossier:** a co-edited character sketch of you — the most valuable artifact; portable, inspectable, yours.
- **Persona stability + referential continuity** — recalls your past like a friend, not a search engine.
- **Charter to disagree:** names value/behavior gaps and avoidance (“you’ve reviewed this five times — kill it or schedule it”).
- **Grounded motivation:** *praemeditatio* / view-from-above framings from *your own words* and horizons — never a generic Stoic feed.
- **Proactive surfacing** when reachable: morning brief, evening reflection, “I noticed something.”

### 4.9 Unique-ability discovery — *the long-arc payoff*
The thing effortless for you and hard for others — which the system has the corpus and distance to detect. Signals: **energy** (does the writing sound alive or dead?), **effortlessness** (where you compress what others expand), **cross-domain patterns** (the move underneath *all* projects), **external signal** (what people keep asking you about), and **failure modes** (what drains you, by negation). Output: a quarterly, co-refined unique-ability hypothesis — the fifth draft sharper than anything you’d reach alone.

-----

## 5. How “learning” actually works

Local and **inspectable** — updating structured artifacts, not live fine-tuning:
- the **dossier** (the model of you),
- **weighting heuristics** (urgency vs. energy vs. values in the surface),
- a few **few-shot exemplars** from past overrides, fed back into the surface prompt.

Each override reason routes to the layer it informs:

|Override reason                   |Updates                                       |
|----------------------------------|----------------------------------------------|
|“Too fried for deep work”         |energy model                                  |
|“This is actually more urgent”    |horizon weighting / leverage math             |
|“Blocked, waiting on Sarah”       |a missed dependency (→ Waiting For)           |
|“I’d rather be with my kids today”|a **values** signal — raises that weight      |
|“I keep not doing the hard thing” |a **failure-mode** signal — triggers push-back|

You can read what the system thinks it learned and correct it. Never a black box.

-----

## 6. Architecture

**Data model.** Everything is an “item with a type” (task / note / project / reference / goal / fragment). Shared fields (project link, `defer_until`, status, created, source) plus type-specific fields. One capture pipeline, one tickler, one search — branching only where it must.

**Sync & topology.** Full GTD database on every device (desktop + mobile). AI runs only on your strongest node (desktop); the phone calls it when reachable (home network or WireGuard/Tailscale). Graceful degradation to a plain GTD tool with no AI. Local-first with end-to-end encrypted sync (relays store only unreadable blobs); CRDT merge reconciles offline edits.

**Local AI stack.** All generation/embedding on-device, never the network. ~7–8B instruct model for parse/clarify/route; tiny embedding model for search. *Depth-layer tension:* the small model is the weakest link for dossier synthesis and unique-ability reasoning. Options (decide deliberately): (1) run rare quarterly/annual syntheses against a larger quantized local model (e.g. 70B) on schedule, or (2) point the depth layer at a stronger remote model with explicit consent and a redacted dossier. Cheap daily work stays on-device either way.

-----

## 7. Risks & anti-patterns (designed against)

- **Sycophancy** → charter + separate values-vs-behavior memory.
- **Motivational slop** → cite *your* voice and horizons, never generated sentiment.
- **System-as-procrastination** → rituals are bounded and agent-driven, not open-ended tinkering.
- **Dependency** → push toward people and your own judgment; notice and counter over-reliance.
- **Self-model drift** → regular dossier reviews so the two models of you don’t diverge.
- **Panopticon cost** → curated absorption (§3.4); total capture ages into a liability.
- **Third-party consent** → retain extracted commitments/decisions only; no durable archive of others’ private messages. A policy constraint.
- **Day-one emptiness** → immediate GTD utility carries the product while depth compounds.
- **Lock-in** → dossier and memories are portable, inspectable, user-owned, open-format.

-----

## 8. Phased rollout

- **Phase 0 — Substrate seed (build first).** Daily journal + weekly synthesis + a co-edited dossier. Six months of this grounds everything else.
- **Phase 1 — GTD core (immediate utility).** Capture → Clarify → Organize → weekly Reflect → daily Engage with the one-sentence override. Local model for parse/clarify/route; Tickler + Notes + local search. Ships value in a week and generates the corpus.
- **Phase 2 — Learning engine.** Route override reasons into weighting heuristics, energy model, and exemplars; the surface measurably improves; confidence-gated auto-routing matures.
- **Phase 3 — Companion wakes up.** ~6–8 weeks in: pattern detection, first dossier draft, proactive surfacing, grounded motivation. Voice emerges from real material.
- **Phase 4 — The long arc.** Quarterly horizon review, annual arc letter, unique-ability hypothesis; larger-model syntheses on schedule (per §6).

-----

## 9. Open questions

1. **Surface UX.** What does the morning surface concretely look like, and the lightest possible deviation log (≤ one sentence)?
2. **Depth-model decision (§6).** Local-70B-on-schedule vs. consented-redacted-remote — pick before the first annual letter.
3. **Ingestion bridges.** Which streams first, export vs. live bridge, and the exact retain/evaporate policy.
4. **Dossier schema.** What’s structured vs. free-prose, and the review cadence that prevents drift.
5. **Trust ramp.** How aggressively does auto-routing earn autonomy as its accept-rate climbs?

-----

*A synthesis to iterate on, not a contract. The next artifact is the §9.1 morning-surface mock + deviation-log interaction — everything else is infrastructure for that one screen.*
