# Feature Research

**Domain:** Local-first GTD task/project manager fused with an AI companion/advisor (journaling + personal-memory) layer
**Researched:** 2026-06-14
**Confidence:** HIGH (GTD table stakes, companion table stakes), MEDIUM (companion differentiator landscape — the fusion is largely unprecedented)

> Scope: spec Phases 0–3 (daily / weekly / **monthly** rhythms). Quarterly/annual long-arc features are anti-features **for this milestone** (see Anti-Features). The spec's Section 4 is the canonical feature list; this document categorizes those features against the competitive landscape and separates day-one utility from the compounding depth layer.

---

## Feature Landscape

The product fuses two lineages. Table stakes are inherited from each:

- **Lineage A — GTD task/project managers:** Things, OmniFocus, Todoist, TickTick, Org-mode, Logseq/Obsidian-as-PKM.
- **Lineage B — AI journaling / companion / personal-memory:** Rosebud, Stoic, Reflectly, Reflection.app, plus the LLM long-term-memory research line (MemoryBank, persistent user profiles).

### Table Stakes — GTD Core (Users Leave Without These)

Day-one utility. Missing any of these and the product is not a credible task manager; the depth layer never gets a chance to compound because the user churns in week one. The spec's "useful day one" principle (§3.6, §7 day-one-emptiness) depends entirely on this block.

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Frictionless capture / inbox | Every GTD tool's core promise: get it out of your head in one move. Offline, never blocks. | LOW | Append-only, immutable inbox. Must work with zero model availability. Spec §4.1. |
| Natural-language date parsing | Todoist/TickTick set the bar ("follow up next Monday" → date). Users expect typing dates, not picking them. | MEDIUM | "next Monday" → `defer_until`. Grammar-constrained decoding for reliability. Degrade to manual entry if no model. |
| Core GTD lists | Inbox, Next Actions, Projects, Waiting For, Someday/Maybe, Calendar, Reference. The canonical GTD object set. | LOW–MEDIUM | Spec §4.3. All seven are table stakes — Waiting For and Someday/Maybe are the ones lesser apps (Todoist) omit and serious users miss. |
| Projects with a defined next action | OmniFocus enforces this; it is the definition of a non-stalled project. | LOW | "No next action = a stall the weekly review catches." Spec §4.3. |
| Contexts / tags as filter dimensions | `@home`, `@computer`, energy, time-required. GTD contexts; OmniFocus perspectives. | LOW | These are the dimensions the daily surface filters on — load-bearing for the differentiator, not decorative. |
| Defer date vs due date distinction | OmniFocus's signature: "available on" ≠ "due on." Power users will not accept conflation. | MEDIUM | Spec elevates this to **tickler (soft/reversible) vs calendar (hard landscape) never conflated** — a sharper version of the same principle. §4.6. |
| Tickler / `defer_until` resurfacing | "43 folders digitized." Deferred items must come back, not rot. | MEDIUM | Daily sweep resurfaces due items into inbox. Also the mechanism that rescues Someday/Maybe. §4.6. |
| Weekly review | The keystone GTD ritual. OmniFocus has a dedicated Review mode tracking last-reviewed-per-project. | MEDIUM | Baseline (list of what needs review) is table stakes; the *agent-driven* version is a differentiator (see below). |
| Clarify / process inbox to zero | Items must move from raw capture to organized. One-tap accept/edit. | MEDIUM | LLM proposes classification (actionable? next action? project? reference?), user disposes. §4.2. |
| Calendar view of hard-landscape items | OmniFocus Forecast; every serious GTD tool shows time-anchored items. | MEDIUM | Distinct from soft tickler items. |
| Notes / reference storage with search | Replaces the notes app; long-form content has to live somewhere searchable. | MEDIUM | Local semantic search (embedding + local vector store), fully offline. §4.7. |

### Table Stakes — Companion / Journaling Core

For the depth layer to be a *credible* companion (not a gimmick), these are the floor set by Rosebud/Stoic/Reflection. They are table stakes **for the companion to feel real**, but they are NOT day-one-utility table stakes — the GTD block above carries the product while these warm up over weeks (spec §4.8: "runs from day one but stays quiet for weeks").

| Feature | Why Expected | Complexity | Notes |
|---------|--------------|------------|-------|
| Daily journal with gentle prompt | The core journaling-app loop (Rosebud, Stoic, Reflectly). | LOW–MEDIUM | "Gentle nudge," not nagging. Each entry a re-readable artifact. §4.5. This is the Phase 0 substrate seed. |
| Persistent memory across entries | Rosebud's headline differentiator vs Reflectly (which has none). Users feel betrayed by amnesia. | HIGH | The hard part. Spec mandates **structured multi-layer memory** (traits · patterns · loads · commitments), not "embedding soup." §4.8. |
| Pattern / theme surfacing | Reflection.app and Rosebud "reveal patterns in your emotional world." | MEDIUM | Emerges from accumulated corpus — "observations around month three." |
| Referential continuity ("remembers like a friend") | The thing that makes memory feel human rather than like search. | HIGH | Persona stability + referential continuity. §4.8. Distinguishes companion from RAG-over-notes. |
| Weekly / periodic synthesis | Stoic's weekly review; the natural cadence above daily journaling. | MEDIUM | Weekly synthesis letter → **monthly reflection** (the longest cadence in this milestone). §4.5. |

### Differentiators (Competitive Advantage)

These align directly with PROJECT.md Core Value. No competitor in either lineage combines them; the fusion is the moat. These are where engineering effort should concentrate after the table-stakes floor is in.

| Feature | Value Proposition | Complexity | Notes |
|---------|-------------------|------------|-------|
| **Morning surface: 2–3 qualitatively different day-shapes** | Not a flat to-do list — distinct *modes* (deep-work, backlog, relationships, recovery). "Options, not an answer" respects autonomy and makes the choice a clean signal. | HIGH | THE front door. Everything else is infrastructure for this one screen (spec §9, PROJECT.md). No GTD app offers shaped alternatives; they offer one filtered list. |
| **The "why" leverage chain** | Each shape carries task → project → area → stated values. Makes the recommendation *true* rather than generic. | HIGH | Depends on projects linking up to areas/horizons (§4.3). This is what GTD tools' "tags" and journaling apps' "insights" individually cannot do. |
| **One-sentence override path** | "Doing X instead, because Y." The primary learning signal; the gold. Hard UX constraint: ≤ one sentence or it starves the engine. | MEDIUM | Capture is simple; the *discipline* (never let it cost more than a sentence) is the design challenge. PROJECT.md hard constraint. |
| **Learning engine: route override reasons into inspectable artifacts** | Each "because Y" updates the layer it informs (energy model, horizon weighting, missed dependency, values signal, failure-mode signal). | HIGH | Spec §5 table. Updates dossier + weighting heuristics + few-shot exemplars — **never opaque weights.** The surface measurably improves over time. |
| **Inspectable, correctable learning** | User can read what the system thinks it learned and fix it. Anti-black-box. | MEDIUM | A trust feature. Directly counters the "memory-induced sycophancy" risk found in the LLM-memory research. |
| **Living dossier (co-edited, portable)** | A character sketch of the user — "the most valuable artifact." Inspectable, open-format, user-owned. | HIGH | Goes beyond Rosebud's opaque profile: the user co-edits it. Anti-lock-in (§7). Phase 0 seed, matures through Phase 3. |
| **Charter to disagree / anti-sycophancy** | "You've reviewed this five times — kill it or schedule it." Names value/behavior gaps and avoidance. | HIGH | Anti-sycophancy as a *requirement, not a tone* (§3.3, §7). The LLM-memory literature confirms long histories *increase* flattery — this fights an active failure mode, so it needs explicit engineering, not prompt vibes. |
| **Stated values tracked separately from observed behavior** | The structural precondition for the gap to surface — you can't name drift you don't measure. | MEDIUM | Two separate memory stores. §3.3. Without this, the charter-to-disagree has nothing to point at. |
| **Grounded motivation (praemeditatio / view-from-above)** | Framings drawn from *the user's own words and horizons* — never a generic Stoic feed. | MEDIUM | The anti-"motivational slop" guardrail (§7). Differentiates from Stoic-app generic philosophy quotes. |
| **Agent-driven weekly review** | Surfaces stalled projects, orphaned/stale actions, aged-out Waiting-Fors, drift from horizons — actively, not as a checklist. | MEDIUM–HIGH | Baseline review is table stakes; the *agent doing the surfacing* is the differentiator. §4.5. |
| **Proactive surfacing when reachable** | Morning brief, evening reflection, "I noticed something." The companion initiates. | MEDIUM | Bounded and agent-driven (counters system-as-procrastination, §7). Most journaling apps are pull-only; this is push, carefully. |
| **Confidence-gated auto-filing with trust guardrail** | Auto-file the obvious; always ask on the risky. "Filed automatically since last review" list with one-tap recategorize. | MEDIUM | The trust ramp (open question §9.5). Earns autonomy as accept-rate climbs. Original captures immutable; router writes only derived items. |
| **Auto-linked knowledge graph from capture** | Notes grow links automatically (cf. Rhizome for Obsidian), not via manual filing. | MEDIUM | Buried commitments extracted to next actions; body filed as reference. §4.7. Removes the PKM "manual linking tax." |
| **Local-first sovereignty (model-of-you never leaves device readable)** | The whole privacy posture. A differentiator against every cloud journaling app (Rosebud et al. are cloud, even if encrypted). | HIGH | On-device generation + embedding. Graceful degradation to plain GTD with no model. Architectural, not a feature toggle. |
| **Model-agnostic, hardware-aware harness** | Swap parse/clarify/route + embedding backends; benchmark across models and machines. | HIGH | PROJECT.md key decision. Enables the experiment-friendly posture; not user-facing but shapes the whole build. |

### Anti-Features

Two classes: (1) generically problematic features common in the space, and (2) **out-of-scope-this-milestone** long-arc items the spec explicitly defers (treat as anti-features for THIS milestone to prevent scope creep).

| Feature | Why Requested / Surface Appeal | Why Problematic (this milestone) | Alternative |
|---------|-------------------------------|----------------------------------|-------------|
| **Quarterly horizon review** | Natural next cadence above monthly; in spec §4.5 / Phase 4. | Long-arc rhythm; out of scope this milestone (PROJECT.md, spec Phase 4). Adding it now pulls in larger-model syntheses prematurely. | Ship daily/weekly/**monthly** first; quarterly is the next milestone. |
| **Annual arc letter** | Compelling year-in-review payoff. | Yearly cadence; explicitly excluded ("no very-long-term things"). Cannot be validated within this milestone. | Defer to Phase 4. The corpus this milestone generates is its prerequisite. |
| **Unique-ability hypothesis discovery** | The "long-arc payoff" (§4.9) — the most seductive feature in the spec. | Requires *months* of corpus + a stronger model than the daily ~7–8B. Premature = low-quality, trust-destroying output. | Defer to Phase 4. Build the corpus-generating loop now; the hypothesis is the reward later. |
| **Scheduled larger-model (70B) syntheses** | Better depth-layer reasoning. | Only matters for quarterly/annual work (spec §6); pulls in hardware/scheduling complexity with no in-milestone payoff. | Daily work stays on-device ~7–8B. Revisit the depth-model decision (§9.2) before the first annual letter. |
| **Consented-remote depth model** | Stronger synthesis via remote model + redacted dossier. | Tied to deferred long-arc syntheses; introduces privacy-redaction surface area not needed this milestone. | Keep everything on-device this cut. Open question for Phase 4. |
| **Mobile app UI** | Capture-on-the-go is genuinely valuable. | Desktop-first this milestone; mobile is additive. Building it now doubles UI surface. | Data model is CRDT/sync-ready so mobile slots in later without rewrite. Desktop capture frontends (hotkey, share sheet, voice) cover the core loop. |
| **Multi-device E2E-encrypted sync / CRDT merge** | Expected of a modern local-first app. | Sync infrastructure is a milestone of its own; not needed for single-desktop validation. | Lay the foundation *in the data model* (CRDT-ready) now; build the relays later. |
| **Live ingestion bridges (Telegram/WhatsApp)** | Curated absorption of real conversations (§4.1). | Open question (§9.3); retain/evaporate policy + third-party consent unresolved. High privacy/complexity risk. | Capture frontends cover the core loop. Revisit ingestion + the exact retain/evaporate policy as a discrete decision. |
| **Total capture / log everything** | "Never lose anything" feels safe. | "Logging everything knows you *worse*"; total capture ages into a panopticon liability (§3.4, §7). | **Curated absorption** — ingest widely, retain selectively. Extracted commitments/decisions only. |
| **Sycophantic / engagement-optimized companion** | Feels good; drives daily-active-use metrics (Reflectly-style). | Directly destroys the product's value (§3.3, §7). LLM-memory research confirms long histories drift toward flattery. | Charter to disagree + values-vs-behavior memory as architecture, not tone. |
| **Generic motivational content / Stoic quote feed** | Easy to ship; Stoic app does it. | "Motivational slop" — corrodes trust (§7). | Ground every framing in the user's own words and horizons. |
| **Opaque ML personalization / live fine-tuning** | "It just learns." | Violates the inspectable-artifacts principle (§5). User can't read or correct it. | Update structured artifacts (dossier, heuristics, exemplars) the user can read and edit. |
| **Open-ended tinkering / configurability rabbit holes** | Power users love knobs. | "System-as-procrastination" (§7) — the tool becomes the avoidance. | Rituals are bounded and agent-driven, not open-ended. |
| **Collaboration / shared projects / team features** | Standard in Todoist/TickTick. | This is a *sovereign individual* tool; collaboration contradicts the local-first model-of-you posture. | Single-user by design. Not on any roadmap. |
| **Habit tracking / streaks / gamification** | TickTick and Stoic both ship it; users ask. | Streak mechanics are an engagement dark-pattern at odds with "the friend who tells you the hard thing." | Energy/pattern observation via the companion serves the genuine need without gamification. |

---

## Feature Dependencies

```
Capture (immutable inbox, offline)
    └──requires──> nothing (foundation; must work with zero model)

Clarify (LLM classify, one-tap accept)
    └──requires──> Capture
    └──requires──> Model harness (parse/clarify/route backend)

Organize (GTD lists + contexts + project→area links)
    └──requires──> Clarify
    └──enables───> the "why" leverage chain

Tickler (defer_until + daily sweep)
    └──requires──> Organize (items to defer)
    └──rescues───> Someday/Maybe

Morning Surface (2–3 day-shapes + why)
    └──requires──> Organize (project→area→values chain)
    └──requires──> Contexts/energy/time tags (filter dimensions)
    └──requires──> Model harness

Override capture (one sentence)
    └──requires──> Morning Surface (you override a surfaced option)

Learning engine (route reasons → artifacts)
    └──requires──> Override capture        ← THE critical chain
    └──requires──> Living dossier + weighting heuristics + exemplar store
    └──feeds back─> Morning Surface (improves it over time)

Living dossier
    └──seeded by──> Daily journal + weekly synthesis (Phase 0 substrate)
    └──updated by─> Learning engine
    └──enables───> Charter to disagree, Grounded motivation

Charter to disagree
    └──requires──> Stated-values store  AND  Observed-behavior store (the gap)

Companion proactive surfacing
    └──requires──> Living dossier + accumulated corpus (weeks of substrate)

Notes knowledge graph
    └──requires──> Local embeddings + vector store
    └──shares────> the one capture/clarify pipeline
```

### Dependency Notes — the load-bearing chain

- **Learning engine requires override capture requires the morning surface.** This is the spine and the explicit downstream concern. You cannot build the learning engine first; it has nothing to learn from until the surface exists and produces overrides. Phase ordering must be: Organize → Surface → Override → Learning. (Matches spec Phase 1 → Phase 2.)
- **The "why" leverage chain requires project→area→values links in Organize.** If projects don't link up to areas/horizons, the surface's "why" is generic — which is exactly the failure mode the product exists to avoid. The data model must carry this from day one.
- **Charter to disagree requires two separate memory stores** (stated values vs observed behavior). If memory is unified, the gap is structurally invisible and anti-sycophancy is impossible. This is a data-model decision, not a later add-on.
- **Companion depth requires accumulated corpus.** The dossier, pattern detection, and proactive surfacing are all gated on weeks of substrate. This is *why* Phase 0 (substrate seed: journal + synthesis + dossier) is built first even though Phase 1 GTD ships user-visible value sooner — Phase 0 is quietly generating the corpus the companion needs.
- **Everything degrades to plain GTD when no model is reachable.** Capture, lists, tickler, calendar must function with zero AI. The model harness is a dependency for the *intelligent* features, never for the substrate.

---

## MVP Definition

### Launch With (v1 — the daily loop that must work)

If everything else fails, this loop must work (PROJECT.md Core Value): **surface → choose-or-override → learn.**

- [ ] Capture — immutable inbox, offline, NL date parsing — *day-one utility, foundation of everything*
- [ ] Clarify — LLM classify + one-tap accept/edit + auto-file-the-obvious — *gets inbox to zero*
- [ ] Organize — the seven GTD lists + contexts/energy/time tags + project→area links — *substrate for the "why"*
- [ ] Tickler — `defer_until` + daily sweep; distinct from calendar — *nothing rots silently*
- [ ] Morning Surface — 2–3 day-shapes, each with its "why" leverage chain — *the front door, the whole point*
- [ ] One-sentence override — "doing X instead, because Y" — *the gold; the learning signal*
- [ ] Daily journal + weekly synthesis + first dossier draft — *Phase 0 substrate seed; corpus generator*
- [ ] Model harness with graceful degradation to plain GTD — *sovereignty + reliability*

### Add After Validation (v1.x — the compounding depth layer)

Trigger: the daily loop is in steady use and a corpus exists (weeks of overrides + journal entries).

- [ ] Learning engine — route override reasons into dossier / weighting heuristics / exemplars — *trigger: enough overrides to learn from*
- [ ] Inspectable, correctable learning view — *trigger: learning engine produces artifacts worth showing*
- [ ] Agent-driven weekly review — *trigger: enough projects/Waiting-Fors to surface stalls in*
- [ ] Confidence-gated auto-routing maturation + trust-ramp — *trigger: accept-rate data exists to gate on*
- [ ] Companion wake-up: pattern detection, dossier maturation, proactive surfacing, grounded motivation — *trigger: ~6–8 weeks of substrate (spec Phase 3)*
- [ ] Charter to disagree + values-vs-behavior gap surfacing — *trigger: dossier mature enough to have a defensible point of view*
- [ ] Notes knowledge graph + local semantic search — *trigger: enough notes to link; can ship earlier if cheap*
- [ ] Monthly reflection artifact — *trigger: a month of weekly syntheses to synthesize*

### Future Consideration (v2+ — next milestone, explicitly deferred)

- [ ] Quarterly horizon review — *defer: long-arc rhythm, needs larger-model syntheses*
- [ ] Annual arc letter — *defer: yearly cadence, needs a year of corpus*
- [ ] Unique-ability hypothesis discovery — *defer: needs months of corpus + stronger model*
- [ ] Mobile UI — *defer: data model is sync-ready; additive later*
- [ ] Multi-device E2E sync / CRDT merge — *defer: foundation in data model now, relays later*
- [ ] Live ingestion bridges (Telegram/WhatsApp) — *defer: retain/evaporate + consent policy unresolved (§9.3)*

## Feature Prioritization Matrix

| Feature | User Value | Implementation Cost | Priority |
|---------|------------|---------------------|----------|
| Capture (immutable, offline) | HIGH | LOW | P1 |
| Clarify (LLM classify + accept) | HIGH | MEDIUM | P1 |
| Core GTD lists + contexts | HIGH | MEDIUM | P1 |
| Tickler / defer_until | HIGH | MEDIUM | P1 |
| Morning surface (2–3 shapes + why) | HIGH | HIGH | P1 |
| One-sentence override capture | HIGH | MEDIUM | P1 |
| Daily journal + weekly synthesis | MEDIUM | MEDIUM | P1 (substrate seed) |
| Model harness + graceful degradation | HIGH | HIGH | P1 |
| Living dossier (first draft → co-edit) | HIGH | HIGH | P1 seed / P2 mature |
| Learning engine (route → artifacts) | HIGH | HIGH | P2 |
| Inspectable/correctable learning | HIGH | MEDIUM | P2 |
| Agent-driven weekly review | HIGH | MEDIUM | P2 |
| Confidence-gated auto-routing + trust ramp | MEDIUM | MEDIUM | P2 |
| Charter to disagree + values/behavior gap | HIGH | HIGH | P2 |
| Proactive surfacing / companion wake-up | MEDIUM | MEDIUM | P2 |
| Grounded motivation | MEDIUM | MEDIUM | P2 |
| Notes knowledge graph + semantic search | MEDIUM | MEDIUM | P2/P3 |
| Monthly reflection | MEDIUM | LOW | P2 |
| Quarterly/annual/unique-ability | (deferred) | HIGH | P3 (next milestone) |

**Priority key:** P1 = must have for launch (the daily loop) · P2 = the compounding depth layer, add as corpus accumulates · P3 = next milestone

## Competitor Feature Analysis

| Feature | GTD lineage (Things/OmniFocus/Todoist/TickTick) | Companion lineage (Rosebud/Stoic/Reflectly/Reflection) | Our Approach |
|---------|--------------------------------------------------|--------------------------------------------------------|--------------|
| Capture / inbox | Yes — core; NL parsing best in Todoist/TickTick | N/A | Immutable, offline, NL-parsed, multi-frontend; never blocks on model |
| Defer vs due distinction | OmniFocus yes; Todoist no | N/A | Tickler (soft) vs calendar (hard), never conflated |
| Weekly review | OmniFocus dedicated Review mode; others manual | Stoic weekly review | **Agent-driven**: actively surfaces stalls/drift |
| "What should I do today" | Filtered list (one answer) | N/A | **2–3 qualitatively different shapes** with leverage-chain "why" |
| Learning from user choices | None (static rules/filters) | Pattern surfacing (opaque) | **Override reason → inspectable artifacts**; user can correct |
| Persistent memory | N/A | Rosebud yes; Reflectly none | Structured multi-layer; **on-device, inspectable, portable** |
| Anti-sycophancy | N/A | None — most are supportive/affirming | **Charter to disagree** + values-vs-behavior memory as architecture |
| Motivation | N/A | Stoic generic quotes | **Grounded** in user's own words/horizons |
| Privacy posture | Local-ish (Things/OmniFocus) to cloud (Todoist) | Cloud (encrypted at best) | **Fully local-first**; model-of-you never leaves device readable |
| Knowledge graph | Obsidian/Logseq (manual links; Rhizome auto) | N/A | **Auto-linked from capture**, local embeddings, offline |

## Sources

- [The Sweet Setup — Things vs OmniFocus vs Todoist GTD comparison](https://thesweetsetup.com/articles/comparison-best-gtd-apps-things-todoist-omnifocus/) — GTD feature table stakes (MEDIUM)
- [Inside OmniFocus — GTD whitepaper / Review mode / Forecast](https://inside.omnifocus.com/gtd-whitepaper) — defer vs due, review mode, perspectives (HIGH, official)
- [saner.ai — 9 Best GTD Apps 2026](https://blog.saner.ai/best-gtd-apps/) — current GTD landscape (MEDIUM)
- [Rosebud — AI journaling app](https://www.rosebud.app/) — persistent memory, therapist-designed prompts, encryption (MEDIUM)
- [mylifenote.ai — AI Journaling Apps Compared 2026](https://blog.mylifenote.ai/ai-journaling-apps-compared/) — Rosebud/Stoic/Reflectly/Reflection feature split, persistent-memory-vs-none (MEDIUM)
- [Reflection.app](https://www.reflection.app/) — past-notes analysis, relationship surfacing, auto-tagging (MEDIUM)
- [arXiv — Persistent Memory and User Profiles in LLM Agents (2510.07925)](https://arxiv.org/abs/2510.07925) — structured user profiles, persistent memory (HIGH)
- [arXiv — Trustworthy Memory Search for Personal AI Agents](https://arxiv.org/html/2606.06054v1) — long-term-memory-induced sycophancy as a real failure mode (HIGH)
- [AAAI / arXiv — MemoryBank](https://arxiv.org/pdf/2305.10250) — long-term memory + user-portrait drawing (HIGH)
- [GitHub — Rhizome (local-first semantic backlinks for Obsidian/Logseq)](https://github.com/matzalazar/rhizome) — auto-linking via local sentence-transformer, no cloud (MEDIUM)
- `telos-product-spec.md` §1–§9 — canonical feature list (Section 4) and design principles (primary source)
- `.planning/PROJECT.md` — scope boundaries, Core Value, Out-of-Scope reasoning (primary source)

---
*Feature research for: local-first GTD + AI companion fusion*
*Researched: 2026-06-14*
