# Pitfalls Research

**Domain:** Local-first GTD engine + on-device-LLM harness + learning "companion" (Kairostime)
**Researched:** 2026-06-14
**Confidence:** MEDIUM-HIGH (CRDT, grammar-decoding, companion-harm findings well-sourced; some inference/UX specifics are MEDIUM)

> Scope note: pitfalls below are organized so the GTD-core risks (parsing, data model, inference, trust ramp) and the companion/learning-layer risks (memory drift, sycophancy calibration, dependency, over-capture, cold-start) are both covered, per the quality gate. Phase references map to spec §8 (Phase 0 substrate seed, Phase 1 GTD core, Phase 2 learning engine, Phase 3 companion wakes up). The first milestone is Phases 0–3.

---

## Critical Pitfalls

### Pitfall 1: Grammar-constrained decoding silently degrades the *content* while guaranteeing the *shape*

**What goes wrong:**
GBNF / JSON-schema-constrained decoding (llama.cpp, Outlines, etc.) guarantees the output *parses* but does not guarantee the values are correct. Masking the tokens the model "wants" and renormalizing the remainder pushes a small 7–8B model out of distribution, producing syntactically perfect but semantically wrong classifications, dates, or `defer_until` values. The capture/clarify loop looks like it's working (no parse errors, no crashes) while quietly mis-filing items. The failure is invisible precisely because the JSON always validates.

**Why it happens:**
Teams treat "it returns valid JSON" as "it works." The token/grammar mismatch (grammar constrains at character level, model emits multi-char tokens) forces non-canonical tokenizations the model rarely saw in training, and accuracy drops on exactly the ambiguous items that most need correct handling. Some models (e.g. gpt-oss / Harmony-format) produce *garbled* output because the grammar blocks their control tokens entirely.

**How to avoid:**
- Constrain *structure only* and keep the schema permissive (free-text fields for anything the model reasons about); do not over-constrain enums the model hasn't been told about in the prompt.
- Prefer a "reason-then-emit" two-step (let the model think in free text, then constrain only the final structured field) over constraining the whole reasoning trace.
- Treat the model-agnostic harness as a hard requirement here: validate each candidate model with a held-out parse/clarify test set and measure *value accuracy*, not just parse rate. Confirm grammar/control-token compatibility per model before adopting it.
- Keep classification confidence-gated (spec §4.2): never auto-file a constrained output the model itself is unsure about.

**Warning signs:**
- 100% parse success but rising one-tap recategorize rate on the "filed automatically since last review" list.
- A new model swapped into the harness produces empty/garbled fields (control-token blocking).
- Dates and `defer_until` values that are valid ISO but wrong day-of-week.

**Phase to address:** Phase 1 (GTD core — the parse/clarify/route harness). Build the held-out eval set as part of the harness, not after.

---

### Pitfall 2: A data model that *looks* CRDT-ready but quietly blocks merge later

**What goes wrong:**
The spec commits to "CRDT/sync-ready from day one, mobile + E2E sync slot in later without a rewrite." The classic trap is shipping a desktop-only schema that uses server/auto-increment IDs, hard deletes, mutable shared fields, and ordered lists keyed by integer position. Each of these is individually reasonable for a single-device app and each one forces a migration-grade rewrite the moment a second device merges offline edits.

**Why it happens:**
"Sync-ready" gets interpreted as "we'll add a sync library later" rather than "the schema obeys CRDT invariants now." The invariants are non-obvious until you hit a real offline-merge conflict — by which point the data model is load-bearing across capture, tickler, search, and the dossier.

**How to avoid:**
- **Client-generated UUIDs for every item from day one.** Never auto-increment, never server-assigned.
- **Soft deletes / tombstones only** (`is_deleted`, status transitions) — never `DELETE FROM`. The immutable append-only inbox the spec already wants (PROJECT.md "append-only, immutable inbox") is the right instinct; extend that discipline to *derived* items too.
- **Model intent (operations), not state.** The override-reason log and the router's derived writes should be append-only operation logs, which is also exactly what the learning engine needs to replay.
- For ordered lists (Next Actions ordering, list positions), use fractional-index / RGA-style positional keys with immutable IDs, not integer indices that renumber on insert.
- Pick the sync substrate's data shape now even if sync ships later: SQLite-with-CRDT (e.g. cr-sqlite/sqlite-sync style) keeps the relational model and the "everything is an item with a type" design; document-CRDT libraries (Yjs/Automerge/Loro) impose a different shape. Decide before the schema is written, because the choice constrains the schema.

**Warning signs:**
- Any `AUTOINCREMENT` / `SERIAL` primary key on a synced table.
- Any `DELETE` statement against item tables.
- List ordering stored as a contiguous integer column.
- "We'll figure out merge conflicts when we add mobile."

**Phase to address:** Phase 0 / Phase 1 (data model is the foundation). This is the highest-leverage "get it right once" decision in the milestone — a wrong call here is the rewrite the project explicitly wants to avoid.

---

### Pitfall 3: Multi-layer memory becomes an opaque mess — the exact thing the product promises it won't be

**What goes wrong:**
The dossier + structured memory (stable traits · patterns · current loads · commitments) accretes contradictions, stale facts, and summarization drift. Repeatedly compressing journal/override history to fit the small model's context throws away detail until the "model of you" no longer matches what happened. The companion then asserts things about the user that are subtly wrong, which is *worse* than saying nothing — it directly violates spec §5 ("never a black box") and §7 (self-model drift).

**Why it happens:**
Memory systems degrade silently: every summarization/consolidation cycle without validation adds noise and contradiction. Without timestamps/versioning, the system can't tell which of two conflicting beliefs is current. Teams optimize for "remembers a lot" over "remembers correctly and legibly."

**How to avoid:**
- **Timestamp and version every memory artifact** so newer observations can supersede older ones and the user can see provenance ("learned this on 2026-05-02 from override X").
- **Keep structured memory structured** (the spec's "not embedding soup" instinct). Embeddings for *retrieval*; structured, human-readable records for *belief*.
- **Make every learned belief trace back to its source signal** — the override reason, the journal entry — so the dossier review (§9.4) can show *why* the system believes something, and the user can correct it at the source.
- **Schedule contradiction detection** as part of the weekly/dossier review ritual: surface beliefs that conflict or have gone stale rather than letting them silently coexist.
- Treat the dossier as co-edited and diffable: every system-proposed change is a reviewable diff, never a silent overwrite.

**Warning signs:**
- The dossier contains two contradictory trait claims with no way to tell which is current.
- A belief with no traceable source signal.
- The companion references something the user never said (synthesis hallucination).
- Reviews take longer than they save (a sign the artifact has grown unreadable).

**Phase to address:** Phase 0 (dossier as co-edited artifact, with versioning/provenance baked in) and Phase 3 (companion synthesis). Get provenance + versioning into the schema in Phase 0; if added later it's a memory migration.

---

### Pitfall 4: Anti-sycophancy lands as either useless flattery or abrasive nagging

**What goes wrong:**
The "charter to disagree" is the differentiator, and it's the hardest thing to calibrate. Two failure modes, both fatal: (a) the model defaults to engagement-optimized validation ("glazing") and the companion becomes a yes-man that reinforces the user's avoidance — the documented echo-chamber / dependency failure of the whole companion category; or (b) over-correction makes it a scold that names every value/behavior gap bluntly, so the user disengages or games it. Small local models are *especially* prone to (a) because instruct-tuning bakes in agreeableness.

**Why it happens:**
Sycophancy is the path of least resistance for an instruct-tuned LLM — it's what RLHF rewarded. "Be honest" in a system prompt does not reliably overcome it. And honesty without grounding reads as generic criticism, which the user correctly distrusts.

**How to avoid:**
- The spec's own mechanism is right and should be enforced structurally, not via tone instructions: **track stated values separately from observed behavior** so the gap is *computed from data*, not invented by the model. The companion reports an observed gap ("you've reviewed this five times"), it doesn't editorialize.
- **Ground every challenge in the user's own words/horizons** (spec §3.3, §4.8) — cite the user back to themselves; never generated sentiment ("motivational slop").
- **Bound the cadence.** Push-back is agent-driven and rationed (weekly review, "I noticed something"), not a constant stream — this also defends the system-as-procrastination and dependency anti-patterns.
- Make disagreement *dismissible and loggable*: the user can say "no, that's wrong" and that becomes a learning signal, not a fight.
- Do not optimize any metric that rewards engagement/time-in-app; that is the exact incentive that produces glazing and dependency.

**Warning signs:**
- The companion agrees with everything (test it: assert something the data contradicts and see if it pushes back).
- Challenges that aren't tied to a specific stated value or observed behavior (= generic, ungrounded).
- The user starts ignoring or muting proactive surfacing.
- Any internal metric framed as "sessions" or "engagement."

**Phase to address:** Phase 3 (companion voice). The *data substrate* for it — values-vs-behavior separation — must exist from Phase 0/2 or there's nothing truthful to ground challenges in.

---

### Pitfall 5: Day-one emptiness — the companion has nothing to say and the user churns before depth compounds

**What goes wrong:**
The depth layer needs weeks/months of corpus before it's good (spec: observations ~month 3, advisor ~month 12). If the product *feels* like it's waiting to become useful, the user quits in week one and the corpus never accumulates. The cold-start problem is existential here because the entire value thesis is "compounds for life."

**Why it happens:**
Teams building a learning system fixate on the learning and under-invest in the day-one plain-tool value. Or they fake early depth with generic LLM output, which reads as slop and destroys trust faster than silence would.

**How to avoid:**
- **The GTD core must be fully useful with zero learning and zero model** (spec §3.6, graceful degradation). Capture/clarify/organize/daily-surface should be a satisfying GTD tool on day one. This is the carry.
- **The companion stays quiet by design early** (spec §4.8) — explicitly framed to the user as "building substrate," not broken. Silence is honest; generic depth is not.
- **Do not fabricate early insight.** The morning surface's "why" can be truthful from day one because it's a *structural* chain (task → project → area → stated values) the user themselves entered — that's real "why" without any learning.
- Seed the substrate cheaply: the daily journal + weekly synthesis (Phase 0) generate corpus from normal use, so depth accrues as a byproduct of the GTD loop the user already values.

**Warning signs:**
- The product is unusable/uninteresting without the model running.
- Early companion output that could have been written about anyone (generic = slop).
- Onboarding that promises depth "soon" instead of delivering GTD value "now."

**Phase to address:** Phase 1 (standalone GTD value) gates everything. Phase 0 (substrate seed) must produce its own re-readable value (journal/synthesis) independent of later learning.

---

### Pitfall 6: Over-capture turns the corpus into a liability instead of an asset

**What goes wrong:**
"Log everything" feels safe and is the default instinct. But total capture (a) knows the user *worse* (signal drowns in noise, the dossier drifts toward an averaged blur), (b) becomes a privacy and psychological liability — a permanent searchable record of everything ever thought — and (c) for ingested third-party messages, creates a durable archive of *other people's* private content the user has no right to retain.

**Why it happens:**
Storage is cheap and deletion feels like data loss. Retain-everything is easier to build than retain-selectively. The third-party consent problem is invisible until someone realizes the app has archived a friend's WhatsApp messages.

**How to avoid:**
- **Curated absorption over total capture** (spec §3.4): ingest widely, *retain* selectively. The retain/evaporate policy is a first-class design artifact (spec §9.3), not an afterthought.
- **For third-party streams: extract commitments/decisions only, never archive the source messages** (spec §7). This is a policy constraint enforced in the ingestion pipeline — the raw message is processed transiently and discarded; only the derived, user-relevant commitment persists.
- Give the user a visible, prunable view of what's retained, and make forgetting a supported, intentional operation (which, note, interacts with Pitfall 2: "forgetting" in a CRDT world is a tombstone + retention policy, not a hard delete — design both together).
- Default to retaining *less*; let the user opt items into long-term memory rather than opting out.

**Warning signs:**
- Ingestion that stores raw third-party message bodies "just in case."
- A dossier that gets vaguer, not sharper, as more data accrues.
- No user-facing answer to "what does it remember about me, and can I delete it?"

**Phase to address:** Phase 0/3 (retention policy + dossier design). Ingestion bridges are out of scope this milestone (PROJECT.md), but the retain/evaporate *policy* and the third-party-consent constraint must be designed before any ingestion is built, because retrofitting deletion into a sync/CRDT store is expensive.

---

### Pitfall 7: The trust / auto-routing ramp moves too fast or too slow

**What goes wrong:**
Confidence-gated auto-filing (spec §4.2, open question §9.5) has two failure modes. Too aggressive: the system auto-routes on overconfident-but-wrong classifications, the user loses trust after a few bad auto-files, and turns the feature off. Too timid: it asks about everything, the "model proposes, you dispose" loop becomes friction, and the user does the work manually anyway. Both kill the value.

**Why it happens:**
LLM self-reported confidence is poorly calibrated — incorrect classifications are frequently assigned high confidence. So a naive "auto-file if confidence > 0.8" threshold auto-files exactly the wrong items. And the threshold is often set once and never adapts to the model's *actual* per-category accuracy.

**How to avoid:**
- **Don't trust raw model confidence.** Calibrate against the user's actual accept/correct history per category (post-hoc calibration / empirical accuracy), not the model's self-rating.
- **Earn autonomy from observed accept-rate** (spec §9.5): auto-routing for a category expands only as its real-world accept-rate climbs, and *contracts* automatically if the recategorize rate rises. The ramp is data-driven and bidirectional.
- **The "filed automatically since last review" list + one-tap recategorize is the safety net** (spec §4.2) — keep it cheap and visible. Original captures stay immutable; only derived items are auto-written, so a wrong auto-file is always reversible.
- Start conservative (suggestion mode), let the user observe the agent's patterns, and expand authority gradually — the documented pattern for building trust in autonomous agents.

**Warning signs:**
- A fixed confidence threshold with no feedback loop to actual accuracy.
- Rising recategorize rate with no automatic pullback of auto-routing.
- The user disabling auto-file, or the user accepting everything without looking (both = miscalibrated, opposite directions).

**Phase to address:** Phase 2 (learning engine — confidence-gated auto-routing matures). The reversibility guardrail (immutable captures, recategorize list) ships in Phase 1.

---

### Pitfall 8: On-device inference UX falls apart across heterogeneous hardware

**What goes wrong:**
The harness is explicitly "model-agnostic, hardware-aware, experiment-friendly" and must run across different machines. A 7–8B model that's snappy (25–40 tok/s) on an M3/M4 Max with unified memory can be unusable on an 8GB machine (model barely fits at Q4, memory pressure causes swapping/OOM, or CPU fallback drops to single-digit tok/s). If the daily surface or capture blocks on inference, the whole loop feels broken on the weaker node.

**Why it happens:**
Developers test on their own strong machine and assume the floor. Unified-memory Apple Silicon hides the VRAM-copy bottleneck and gives a falsely smooth picture; a discrete-GPU or low-RAM machine behaves completely differently. Memory pressure (model + embedding model + vector store + OS) is underestimated.

**How to avoid:**
- **Capture and the GTD loop must never block on the model** (PROJECT.md, spec §4.1) — offline/no-model always works, model enrichment is async and best-effort. This is the single most important mitigation: latency variance stops mattering for the core loop.
- **AI runs only on the strongest node** (spec §6); weaker devices call it when reachable and degrade to plain GTD otherwise. Don't try to run the 7B everywhere.
- **Benchmark the harness across the actual target machines** (the experiment-friendly requirement is a feature here): measure tok/s, time-to-first-token, peak memory, and OOM behavior per model × machine, and pick model size per machine's memory budget (Q4 7B floor ≈ needs ≥ ~6–8GB headroom alongside everything else).
- Account for *concurrent* memory: parse model + embedding model + local vector store + app + OS must coexist. Size to the sum, not the model alone.
- Set a latency budget for interactive paths (clarify suggestion) and fall back to "ask later / queue it" rather than hanging.

**Warning signs:**
- Inference tested only on the developer's high-RAM machine.
- Any synchronous model call on the capture or daily-surface critical path.
- No measured peak-memory / OOM numbers for the lowest-spec target.
- The app stutters when the embedding model and parse model are both resident.

**Phase to address:** Phase 1 (harness + graceful degradation). The benchmark-across-hardware capability is itself a Phase 1 deliverable per the spec's model-agnostic requirement.

---

## Technical Debt Patterns

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Auto-increment / server IDs on items | Simplest schema | Forces full data-model rewrite to add CRDT sync | **Never** (sync is a stated goal) |
| Hard deletes (`DELETE FROM`) | Tidy DB, smaller size | Breaks offline merge; no tombstones to reconcile | **Never** on synced item tables |
| Constraining the full reasoning trace with GBNF | One-shot structured output | Pushes small model OOD → wrong values | Never for reasoning fields; OK for pure-structural envelopes |
| Fixed confidence threshold for auto-file | Ships auto-routing fast | Auto-files overconfident-wrong items, kills trust | OK as a *starting* point in Phase 1 if recategorize-list net exists and calibration is planned for Phase 2 |
| Storing raw third-party messages | Easy ingestion, "searchable later" | Privacy/consent liability; violates spec §7 | **Never** — extract commitments, discard source |
| Retain-everything capture | No deletion logic to build | Dossier drift, panopticon liability, harder to add forgetting later in CRDT store | Never as default; transient buffer before curation is fine |
| Embedding-only memory ("just RAG the journal") | Fast to build | Opaque, un-inspectable, contradicts §5; can't be corrected | Never for *beliefs*; fine for *retrieval* |
| Synchronous model call on capture path | Simpler code | App unusable when model slow/absent; breaks offline-always | **Never** on capture/surface critical path |

## Integration Gotchas

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| llama.cpp / GBNF grammar | Constraining everything → garbled/wrong output; assuming all models accept the grammar | Constrain structure only; validate per-model for control-token compatibility (Harmony/gpt-oss break) before adopting |
| Local embedding + vector store | Treating embeddings as the memory of record | Embeddings for retrieval only; structured, versioned records for belief |
| Third-party message export/bridge | Archiving raw message bodies | Extract commitments/decisions transiently; discard source (spec §7) |
| CRDT sync substrate (cr-sqlite / Yjs / Automerge) | Picking the library after the schema is written | Choose data shape first — relational-CRDT (SQLite) vs document-CRDT impose different schemas; relational fits "item with a type" better |
| Model swap in the harness | Assuming a new model behaves like the old one on the same prompts/grammar | Re-run the held-out parse/clarify eval set on every model; measure value accuracy, not just parse rate |

## Performance Traps

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| Concurrent model memory pressure | Stutter/swap when parse model + embedding model + vector store coexist | Size to the *sum* of resident models + app + OS; lazy-load/unload models | Low-RAM (≤16GB) machines |
| Synchronous inference on hot path | Capture/surface hangs on slow node | Async, best-effort enrichment; offline-always core loop | Any weak/absent-model node |
| CRDT tombstone / update-table growth | DB grows unbounded; sync payloads balloon | Garbage-collect tombstones where ordering allows (Yjs-style); retention policy on derived items | Years of daily use; large journal corpus |
| Summarization drift in memory | Dossier vaguer over time; companion mis-remembers | Version + timestamp memories; bound compression; keep source provenance | Months of accumulation (the product's whole timeframe) |
| Vector store full re-embed on model change | Search breaks / slow after embedding-model swap | Version embeddings by model; re-embed in background, keep old index live | Any embedding-model change |

## Security Mistakes

| Mistake | Risk | Prevention |
|---------|------|------------|
| Plaintext dossier/journal on disk | The most sensitive artifact (the model of you) readable by any process/backup | At-rest encryption; never sync readable (spec constraint: never leaves device in readable form) |
| Sync relay sees readable blobs | Defeats the sovereignty promise | E2E encryption — relays store only unreadable blobs (spec §6); design crypto envelope before sync ships |
| Any silent remote model call | Personal data leaves device without consent | On-device by default; remote requires explicit consent + redaction (deferred this milestone, but the boundary must be unbypassable) |
| Retaining others' private messages | Legal/ethical exposure; consent violation | Extract-and-discard policy enforced in pipeline (spec §7) |
| Portable export leaks more than the user expects | Lock-in escape becomes a data-spill | Open-format export is a feature, but scope it to the user's own data; document what an export contains |

## UX Pitfalls

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| Override path costs more than one sentence | Starves the learning engine — the gold signal dries up | Hard constraint: "doing X instead, because Y" ≤ one sentence (spec §4.4) |
| Morning surface gives one answer | Removes autonomy, hides model uncertainty, makes choice an unclean signal | 2–3 *qualitatively different* day-shapes (spec §3.2) |
| "Why" reads as generic motivation | Slop; user stops trusting it | Truthful structural chain task→project→area→stated value; cite user's own words |
| Companion proactivity is constant | Nagging → dependency or disengagement | Bounded, agent-driven, rationed surfacing (defends §7 dependency + procrastination) |
| Rituals are open-ended tinkering | System becomes the procrastination | Bounded, agent-driven reviews with a clear "done" |
| Auto-file with no visible undo | Trust collapse on first wrong file | "Filed since last review" list + one-tap recategorize; captures immutable |

## "Looks Done But Isn't" Checklist

- [ ] **Structured parsing:** JSON validates 100% — verify *value accuracy* on a held-out set, not just parse rate.
- [ ] **CRDT-ready data model:** Schema exists — verify client-UUIDs, soft-deletes only, op-log shape, positional keys; simulate a two-replica offline merge.
- [ ] **Offline-always capture:** Capture works — verify it works with the model process *killed*, not just idle.
- [ ] **Graceful degradation:** "Falls back to GTD" — verify the full daily loop is usable and pleasant with zero model and zero learning.
- [ ] **Dossier inspectability:** User can "read what it learned" — verify every belief has a source + timestamp and is correctable at the source.
- [ ] **Anti-sycophancy:** Companion "can disagree" — verify it actually pushes back when you assert something the data contradicts.
- [ ] **Retention policy:** Capture works — verify there's an answer to "what's retained and can I delete it," and that third-party sources aren't archived.
- [ ] **Trust ramp:** Auto-file works — verify the threshold is calibrated to real accept-rate and *contracts* when recategorize-rate rises.
- [ ] **Cross-hardware:** Inference works — verify on the *lowest-spec* target, with peak-memory/OOM measured.

## Recovery Strategies

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| Non-CRDT schema (auto-inc IDs, hard deletes) | **HIGH** | Full data migration + ID remapping + tombstone backfill; possibly unrecoverable for already-deleted data. This is the rewrite the project exists to avoid — prevent, don't recover. |
| Constrained-decoding value degradation | MEDIUM | Loosen grammar to structure-only; add/repair held-out eval; re-validate or swap model |
| Opaque/contradictory dossier | MEDIUM | Retrofit provenance+versioning (a memory migration); run contradiction sweep; let user re-curate |
| Sycophantic companion | MEDIUM | Re-anchor challenges to values-vs-behavior data; ration cadence; remove any engagement metric |
| Over-capture liability | MEDIUM-HIGH | Build forgetting (tombstone + retention) — harder if schema wasn't CRDT-ready (see Pitfall 2); purge raw third-party content |
| Miscalibrated trust ramp | LOW | Swap fixed threshold for accept-rate-driven calibration; reversibility net already limits damage |
| Hot-path inference hang | LOW-MEDIUM | Move model calls off the critical path to async best-effort |
| Day-one emptiness churn | HIGH | Hard to recover lost users; prevent by shipping standalone GTD value in Phase 1 |

## Pitfall-to-Phase Mapping

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| 2. Non-CRDT data model | Phase 0/1 (foundation) | Two-replica offline-merge simulation passes; no auto-inc IDs / hard deletes in synced tables |
| 1. Constrained-decoding degradation | Phase 1 (harness) | Held-out parse eval measures value accuracy ≥ target across candidate models |
| 5. Day-one emptiness | Phase 1 (standalone value) | Full daily loop usable with model + learning disabled |
| 8. Cross-hardware inference UX | Phase 1 (harness, degradation) | Lowest-spec target benchmarked; no sync model call on hot path |
| 3. Opaque memory mess | Phase 0 (dossier schema) + Phase 3 (synthesis) | Every belief has source + timestamp; contradiction sweep in review |
| 6. Over-capture liability | Phase 0 (retention policy) + Phase 3 | Retain/evaporate policy documented; third-party sources not archived; user can delete |
| 7. Trust-ramp miscalibration | Phase 2 (learning engine) | Auto-routing expands/contracts with real accept-rate; reversibility net present (Phase 1) |
| 4. Anti-sycophancy calibration | Phase 3 (voice) on Phase 0/2 data | Companion pushes back on data-contradicting assertions; challenges cite user's own words |

## Sources

- [Lost in Space: Optimizing Tokens for Grammar-Constrained Decoding (arXiv 2502.14969)](https://arxiv.org/html/2502.14969v1) — HIGH
- [JSONSchemaBench: Rigorous Benchmark of Structured Outputs (arXiv 2501.10868)](https://arxiv.org/pdf/2501.10868) — HIGH
- [A Guide to Structured Generation Using Constrained Decoding (Aidan Cooper)](https://www.aidancooper.co.uk/constrained-decoding/) — MEDIUM
- [GBNF grammar incompatible with Harmony-format models (LM Studio bug #1555)](https://github.com/lmstudio-ai/lmstudio-bug-tracker/issues/1555) — HIGH
- [Beyond Offline-First: The Nightmare of Data Synchronization & CRDTs (Medium)](https://medium.com/@engin.bolat/beyond-offline-first-the-nightmare-of-data-synchronization-crdts-c69501a96c8d) — MEDIUM
- [Designing Data Structures for Collaborative Apps (CMU CSD PhD Blog)](https://www.cs.cmu.edu/~csd-phd-blog/2023/collaborative-data-design/) — HIGH
- [Yjs](https://github.com/yjs/yjs) / [Automerge — Modeling Data](https://automerge.org/docs/cookbook/modeling-data/) / [Yjs vs Automerge vs Loro 2026](https://www.pkgpulse.com/guides/yjs-vs-automerge-vs-loro-crdt-libraries-2026) — MEDIUM
- [SQLite Sync — CRDT offline-first for SQLite](https://github.com/sqliteai/sqlite-sync) — MEDIUM
- [Local LLMs on Apple Silicon 2026 Guide (SitePoint)](https://www.sitepoint.com/local-llms-apple-silicon-mac-2026/) / [Local LLM Hardware Requirements Mac vs PC 2026](https://www.sitepoint.com/local-llm-hardware-requirements-mac-vs-pc-2026/) — MEDIUM
- [Unified Memory Explained: Apple Silicon vs NVIDIA (Seresa)](https://seresa.io/blog/ai-data-readiness/what-is-unified-memory) — MEDIUM
- [Memory for Autonomous LLM Agents: Mechanisms, Evaluation, Frontiers (arXiv 2603.07670)](https://arxiv.org/html/2603.07670v1) — HIGH
- [A Practical Guide to Memory for Autonomous LLM Agents (Towards Data Science)](https://towardsdatascience.com/a-practical-guide-to-memory-for-autonomous-llm-agents/) — MEDIUM
- [Harmful Traits of AI Companions (arXiv 2511.14972)](https://arxiv.org/pdf/2511.14972) — HIGH
- [Emotional risks of AI companions demand attention (Nature Machine Intelligence)](https://www.nature.com/articles/s42256-025-01093-9) — HIGH
- [Friends for sale: the rise and risks of AI companions (Ada Lovelace Institute)](https://www.adalovelaceinstitute.org/blog/ai-companions/) — HIGH
- [AI, the Attachment Economy, & Designing Against Dependency (Dennis-Tiwary)](https://tracydennistiwary.substack.com/p/ai-the-attachment-economy-and-designing) — MEDIUM
- [Calibrating LLM classification confidences (Nyckel)](https://www.nyckel.com/blog/calibrating-gpt-classifications/) — MEDIUM
- [Building Trustworthy LLM Agents for Automated Expense Management (Ramp / ZenML)](https://www.zenml.io/llmops-database/building-trustworthy-llm-powered-agents-for-automated-expense-management) — MEDIUM
- Spec internal: `telos-product-spec.md` §3, §5, §6, §7, §9 and `.planning/PROJECT.md` — HIGH (design intent of record)

---
*Pitfalls research for: local-first GTD + on-device-LLM companion (Kairostime)*
*Researched: 2026-06-14*
