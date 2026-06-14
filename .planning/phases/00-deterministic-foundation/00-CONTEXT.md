# Phase 0: Deterministic Foundation - Context

**Gathered:** 2026-06-14
**Status:** Ready for planning

<domain>
## Phase Boundary

Phase 0 lays the deterministic, model-free substrate everything downstream builds on:

- A **unified "item with a type" store** — shared fields (id, type, status, created, source, project link, `defer_until`) plus type-specific payloads — with the **CRDT-ready discipline locked**: client-generated UUIDs, soft-delete tombstones only, and every mutation written to an append-only `(actor, counter)` op log folded into materialized views. GTD lists are **queries/views** over this one store, never separate tables.
- A **model-free capture pipeline** writing an **immutable** append-only inbox, fronted by a global hotkey, quick-text, and on-device voice. Capture never blocks on (and must work with) the model process killed.
- A **daily tickler sweep** that resurfaces due deferred items, keeping soft (reversible) tickler defers distinct from hard calendar commitments.
- The **silent journal + dossier/retention substrate seed**: a model-free daily journal storing re-readable entries, plus schema foundations (provenance, versioning, values-vs-behavior separation) and a documented retain/evaporate policy.

**Not in this phase:** any model/LLM use (Phase 1), clarify/auto-filing/semantic search (Phase 2), the morning surface (Phase 3), the learning engine (Phase 4), the live companion/dossier synthesis (Phase 5), and multi-device sync / a real CRDT engine (deferred milestone — keep the envelope, defer the engine).

</domain>

<decisions>
## Implementation Decisions

### Stack lock
- **D-01:** Lock the backend foundation now — **Rust harness + Tauri 2 + SQLite (via `sqlx`)**, with the append-only op-log → materialized-view discipline as the write path (not in-place row mutation). This is "the one decision that shapes everything"; it was previously "recommended, pending approval" and is now **approved/locked**.
- **D-02:** Frontend is **React + shadcn/ui**. Per the user's global rule, **reuse existing shadcn components — do not author new component primitives.** (Chosen over Svelte for the larger shadcn ecosystem to draw from.)
- **D-03:** Vector store is **sqlite-vec, co-located inside the same SQLite file** as items (one file, one backup, maximally portable/inspectable). Note: Phase 0 does **no** semantic search (that's Phase 2); this locks the storage shape so the foundation is consistent. STATE.md flagged a 30-min spike here — that spike is now resolved in favor of sqlite-vec; planner need not re-open it unless a blocker emerges.

### Capture frontends
- **D-04:** Phase 0 ships **all three** capture frontends named in CAP-05: **global hotkey + quick-text + on-device voice** (a Whisper-class on-device STT). Voice is in scope this phase, not deferred. The hard invariant: every frontend writes the inbox synchronously and works with the model process killed.
- **D-05:** The global hotkey summons a **lightweight, always-on-top quick-capture popup** that takes the thought and vanishes — "get it out of your head in one move" — without requiring the main app to be focused.
- **D-06:** For voice, the **raw STT transcript IS the immutable capture** — it lands verbatim as the append-only inbox item with **no model cleanup at capture time** (keeps capture model-free and the original immutable). Storing the source audio blob was explicitly **not** chosen.

### Tickler resurfacing UX
- **D-07:** When the daily sweep finds due deferred items, they are **silently re-inserted into the inbox, flagged 'resurfaced'** — visible on the next inbox visit, no interrupting notification.
- **D-08:** Soft (reversible) **tickler defers and hard calendar commitments are modeled as distinct concerns**, not a single `defer_until` field plus a soft/hard flag. They render and behave distinctly so the tickler is visibly separate from the calendar landscape (TICK-03). (Both still live over the one unified item store.)
- **D-09:** The sweep runs **on first app-open each day (catch-up, covers a machine that was off) + a daily timer** while open — deterministic and resilient so nothing rots silently.

### Journal & substrate seed
- **D-10:** The daily journal uses a **small hand-authored, deterministically-rotating set of gentle prompts** (e.g. "What mattered today?") — model-free, honest, not generated slop.
- **D-11:** The journal is **always available to open**, plus **one gentle dismissible prompt once a day** (specific time-of-day left to Claude's discretion; bias toward not nagging). Entries are stored as plain, re-readable artifacts and are the only real corpus Phase 0 produces.
- **D-12:** The dossier/memory substrate is **schema + documented policy only — no machinery built**. Phase 0 lays the schema foundations that are expensive to retrofit: (a) **provenance** fields (timestamp + source signal) on the model, (b) **versioning** so a newer belief can supersede an older one (the soft-delete/tombstone + op-log discipline already supplies most of this), and (c) a structural separation of **stated values vs observed behavior** so the gap is expressible later. The **retain/evaporate retention policy is written down as a design artifact**. No retention sweep, no belief-writing — there is no model and no corpus yet to act on.

### Claude's Discretion
- On-device STT model/engine selection for voice (e.g. whisper.cpp + a small quantized model) — research/planning picks; constraint is on-device + model-free at capture.
- Exact item-type payload shapes and op-log reducer internals (LWW for single actor) — standard approaches per ARCHITECTURE.md.
- Time-of-day for the once-daily journal prompt.
- Concrete schema column/table layout for provenance, versioning, and the values-vs-behavior split.

</decisions>

<canonical_refs>
## Canonical References

**Downstream agents MUST read these before planning or implementing.**

### Requirements & roadmap
- `.planning/REQUIREMENTS.md` — Phase 0 requirements: DATA-01..07, CAP-03/04/05, TICK-01..04, REFL-02 (full text + Out of Scope table)
- `.planning/ROADMAP.md` §"Phase 0: Deterministic Foundation" — goal + 4 success criteria
- `.planning/PROJECT.md` — core value, constraints (privacy, CRDT/sync-ready, anti-pattern guardrails), Key Decisions table

### Architecture (the load-bearing patterns for this phase)
- `.planning/research/ARCHITECTURE.md` — esp. **Pattern 3** (CRDT-ready item model via merge-envelope without building sync: client UUIDs + `(actor,counter)` op log + materialized-view reducer), **Pattern 4** (inspectable multi-layer memory — artifacts not weights), the `src-tauri/` project structure, and the suggested build order (store first → capture+tickler → …)
- `.planning/research/PITFALLS.md` — esp. **Pitfall 2** (data model that *looks* CRDT-ready but blocks merge — the highest-leverage "get it right once" decision; HIGH recovery cost), **Pitfall 3** (opaque memory mess — provenance/versioning must be in the schema now), **Pitfall 6** (over-capture / retain-evaporate), and the "Looks Done But Isn't" checklist (offline-always verified with the model *killed*; two-replica merge simulation)

### Stack specifics
- `CLAUDE.md` (project) — full Technology Stack table and version-compatibility notes (Tauri 2.10 + `tauri-plugin-sql` 2.3.2 + `sqlx` 0.8; sqlite-vec; Loro deferred); "What NOT to Use" guardrails; global rule to reuse existing shadcn components
- `.planning/research/STACK.md` — stack rationale and alternatives considered

</canonical_refs>

<code_context>
## Existing Code Insights

### Reusable Assets
- **None — greenfield.** The repo currently contains only `.planning/`, `CLAUDE.md`, and `telos-product-spec.md`. No `src-tauri/` or `src/` yet. Phase 0 scaffolds the project from scratch following the `src-tauri/` structure in `.planning/research/ARCHITECTURE.md`.

### Established Patterns
- The architecture research prescribes a **physical `harness/` vs `llm/` separation** and **`store/` owning the item model + op log + views**. Phase 0 establishes `store/` (and capture/tickler under `harness/`); the `llm/` boundary is Phase 1.

### Integration Points
- Everything downstream reads/writes through the `store/` op-log + view layer. Phase 0 must not lock the schema in a way that forces a rewrite when the model boundary (Phase 1) and CRDT engine (deferred) arrive — the merge-ready envelope is the contract.

</code_context>

<specifics>
## Specific Ideas

- Capture must be provably offline: a Phase-0 exit check is "capture works with the model process killed" (it has no model dependency at all in Phase 0, but the invariant carries forward).
- "Get it out of your head in one move" is the felt quality bar for the hotkey popup.
- Journal silence/quietness is a feature: gentle, dismissible, never nagging — corpus accrues as a byproduct, not a chore.

</specifics>

<deferred>
## Deferred Ideas

- **Storing source audio alongside voice transcripts** — considered for voice capture, not chosen (transcript is the immutable capture). Could revisit if transcription quality auditing is ever needed; carries retention/privacy cost.
- **Active retention/evaporation sweep** (enforcing the retain/evaporate policy in running code) — Phase 0 documents the policy and lays the schema; the enforcement machinery belongs in a later phase once there's a corpus/model generating beliefs (Phase 4/5).
- **Notification/OS-badge nudge on tickler resurface** — Phase 0 uses silent inbox insert; a notification layer could be a later UX addition.
- **Full dossier/companion memory layer** (traits · patterns · loads · commitments, contradiction detection, co-edited diffs, LLM synthesis outside the daily loop) — Phase 5. Phase 0 only lays the provenance/versioning/values-vs-behavior schema foundations it depends on.
- **Multi-device sync + real CRDT engine (Loro)** — explicitly deferred milestone; Phase 0 keeps the merge-ready envelope only.

</deferred>

---

*Phase: 0-Deterministic Foundation*
*Context gathered: 2026-06-14*
