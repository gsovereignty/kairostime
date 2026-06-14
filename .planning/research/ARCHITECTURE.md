# Architecture Research

**Domain:** Local-first GTD engine fused with an inspectable AI-companion layer (desktop, on-device LLM)
**Researched:** 2026-06-14
**Confidence:** HIGH on the structural pattern (deterministic-harness + local-first stack are well-established); MEDIUM on specific CRDT-readiness tactics (verified against current library docs but the "lay foundations without building sync" path is a judgement call, not a single canonical recipe).

## Standard Architecture

The system is best understood as **five concentric responsibilities** sitting on top of one shared store, with a **deterministic harness** owning all orchestration and the **LLM behind a single swappable boundary** that the harness calls — never the other way around.

### System Overview

```
┌──────────────────────────────────────────────────────────────────────┐
│  SURFACE / UI LAYER  (dumb frontends — never block on the model)       │
│  ┌──────────┐ ┌──────────┐ ┌───────────┐ ┌──────────┐ ┌────────────┐ │
│  │ Capture  │ │  GTD     │ │  Morning  │ │ Reviews  │ │  Dossier   │ │
│  │ box/voice│ │  lists   │ │  Surface  │ │ (wk/mo)  │ │  editor    │ │
│  └────┬─────┘ └────┬─────┘ └─────┬─────┘ └────┬─────┘ └─────┬──────┘ │
├───────┼────────────┼─────────────┼────────────┼─────────────┼─────────┤
│  THE HARNESS  (deterministic core — owns the daily loop & all routing) │
│  ┌──────────┐ ┌──────────┐ ┌───────────┐ ┌──────────┐ ┌────────────┐ │
│  │ Capture  │ │ Clarify/ │ │  Surface  │ │ Tickler  │ │  Learning/ │ │
│  │ pipeline │ │  Router  │ │  /Decision│ │  sweep   │ │  Dossier   │ │
│  │          │ │          │ │  engine   │ │ (cron)   │ │  router    │ │
│  └────┬─────┘ └────┬─────┘ └─────┬─────┘ └────┬─────┘ └─────┬──────┘ │
│       │            │            │            │             │          │
│       └────────────┴──── calls LLM ONLY at decision points ──┘        │
│                              │ (one boundary, structured I/O)          │
│                    ┌─────────▼──────────┐                              │
│                    │   LLM HARNESS      │  model-agnostic, hw-aware    │
│                    │  parse · clarify · │  grammar-constrained decode  │
│                    │  route · synthesise│  embed · degrade gracefully  │
│                    └─────────┬──────────┘                              │
├──────────────────────────────┼────────────────────────────────────────┤
│  STORE LAYER  (one unified item store + derived indexes)               │
│  ┌────────────────────────┐ ┌─────────────┐ ┌──────────────────────┐  │
│  │  Item store            │ │  Vector     │ │  Append-only event/   │  │
│  │  (unified item+type,   │ │  index      │ │  op log (CRDT-ready   │  │
│  │   CRDT-ready envelope)  │ │ (sqlite-vec)│ │   merge envelope)     │  │
│  └────────────────────────┘ └─────────────┘ └──────────────────────┘  │
└──────────────────────────────────────────────────────────────────────┘
```

### Component Responsibilities

| Component | Responsibility (what it owns) | Talks to | LLM? |
|-----------|-------------------------------|----------|------|
| **Capture pipeline** | Accept raw input from any frontend, write an *immutable* inbox item, return instantly. Never blocks on model. | Item store (write inbox); enqueues clarify work | No (capture is deterministic) |
| **Clarify / Router** | Classify each inbox item (actionable? next-action? project? reference?), split multi-item dumps, parse NL dates → `defer_until`. Writes only *derived* items; original capture stays immutable. Confidence-gated: auto-file obvious, queue ambiguous for one-tap review. | LLM harness (classify+parse); Item store (write derived) | Yes — at classify/parse decision point |
| **GTD store** | The unified item model + the lists as *views/queries* over it (Inbox, Next Actions, Projects, Waiting For, Someday, Calendar, Reference). Enforces invariants (project must have a next action). | All components read/write here | No |
| **Tickler** | Daily deterministic sweep: find items whose `defer_until ≤ today`, resurface into inbox. Soft/reversible; never touches calendar. | Item store (query+update) | No |
| **Search / Embeddings** | Generate embeddings on item create/update; serve semantic + keyword search; grow note auto-links. | LLM harness (embed); Vector index | Yes — embedding only (no generation) |
| **Surface / Decision engine** | The front door. Deterministically gather candidate items filtered by context/time/energy, compute leverage chains (task→project→area→values), assemble 2–3 *qualitatively different* day-shapes, attach the truthful "why", record the choice/override. | Item store (read), Learning layer (weights+exemplars), LLM harness (phrasing/shape synthesis only) | Yes — at "shape these candidates into options + why" |
| **Learning / Dossier layer** | Route each override reason to the layer it informs; update **inspectable structured artifacts** (dossier, weighting heuristics, few-shot exemplars). Multi-layer memory: traits · patterns · loads · commitments. User-readable + correctable. | Item store, Surface engine (feeds weights/exemplars back), LLM harness (pattern synthesis at review time) | Yes — at periodic synthesis, NOT in the daily loop |
| **LLM harness** | The single swappable boundary. Loads a model, exposes typed verbs (`parse`, `classify`, `route`, `embed`, `synthesise`), enforces grammar-constrained output, reports availability so the harness can degrade. Hardware-aware backend selection. | Called by all "Yes" components above | Is the model |

The architectural rule that makes the whole thing coherent: **every box in the harness row is plain deterministic code. The LLM is a callable behind one interface, invoked at named decision points with assembled context, and its output is validated before it touches the store.** No component "is" an agent that loops.

## Recommended Project Structure

```
src-tauri/                      # Rust backend — the harness lives here
├── store/                      # Unified item store + indexes
│   ├── item.rs                 # Item model: shared fields + typed payloads
│   ├── oplog.rs                # Append-only op log w/ CRDT-ready envelope
│   ├── views.rs                # GTD lists as queries over items
│   └── migrations/             # Schema migrations (treat as load-bearing)
├── harness/                    # Deterministic orchestration (owns the loop)
│   ├── capture.rs              # Inbox write path — never calls LLM
│   ├── clarify.rs              # Router: confidence-gated classify/parse
│   ├── tickler.rs              # Daily sweep (deterministic cron)
│   ├── surface.rs              # Decision engine: gather → shape → why
│   └── learn.rs                # Override-reason routing → artifacts
├── llm/                        # The ONE swappable model boundary
│   ├── backend.rs              # Trait: parse/classify/route/embed/synth
│   ├── llama_cpp.rs            # Default backend (GGUF, GBNF grammars)
│   ├── ollama.rs               # Alt backend (HTTP) for benchmarking
│   ├── grammars/               # GBNF schemas for each structured call
│   └── availability.rs         # Reachability → graceful degradation flag
├── memory/                     # Inspectable learning artifacts
│   ├── dossier.rs              # Co-edited character sketch (structured+prose)
│   ├── weights.rs              # Surface weighting heuristics
│   └── exemplars.rs            # Few-shot override exemplars
└── commands.rs                 # Tauri command surface for the UI
src/                            # Frontend (web tech) — dumb surfaces only
├── capture/                    # Brain-dump box, voice, hotkey handler
├── lists/                      # GTD list views
├── surface/                    # Morning surface + ≤1-sentence override
├── reviews/                    # Weekly/monthly review screens
└── dossier/                    # Read + correct the model-of-you
```

### Structure Rationale

- **`harness/` is plainly separated from `llm/`.** This makes the "harness owns the loop, LLM is called at decision points" principle a *physical* boundary, not just a guideline. A reviewer can grep `harness/` and confirm no control flow lives inside the model.
- **`store/` owns both the item model and the op log.** The lists are *views*, not tables — one capture pipeline, one tickler, one search, branching only in typed payloads.
- **`llm/backend.rs` is a trait with multiple impls.** Model-agnostic + hardware-aware experimentation is structural: swap backend, run the same verbs, compare.
- **`memory/` is its own layer of files, not weights.** The inspectable-artifact requirement is reflected directly: each artifact is a readable, portable, version-controlled file/record.

## Architectural Patterns

### Pattern 1: Deterministic harness calls the LLM at named decision points

**What:** The daily loop, routing, sweeps, and list invariants are ordinary code. The model is invoked only where *judgement* is needed (classify this item, parse this phrase, shape these candidates into options, synthesise this pattern), with the harness assembling the exact context and validating the result. This is the emerging consensus pattern: orchestration should be deterministic and inspectable, with the LLM picking/judging at a point, not driving the loop.

**When to use:** Always, in this product. It is the spec's principle #7 made literal.

**Trade-offs:** More upfront code than "let an agent figure it out", but vastly more reliable (non-determinism compounds: a 99%-per-step agent over 10 steps succeeds ~90%), cheaper (fewer model calls), inspectable, and it gives you graceful degradation for free — if the model is unreachable, the deterministic paths still run.

**Example:**
```rust
// surface.rs — harness owns the loop; LLM is one validated call
let candidates = store.candidates_for(ctx, energy, time_budget); // deterministic
let weighted   = weights.rank(candidates, &dossier);             // deterministic
let exemplars  = exemplars.recent_overrides(3);                  // deterministic
let shapes = match llm.synthesise_dayshapes(&weighted, &exemplars, GRAMMAR_SHAPES) {
    Ok(s) if s.validates() => s,        // model only *shapes* pre-chosen items
    _ => deterministic_fallback_shapes(&weighted), // graceful degradation
};
store.record_surface(&shapes); // harness owns what gets written
```

### Pattern 2: One swappable model boundary with grammar-constrained output

**What:** A single `LlmBackend` trait exposes typed verbs. Every structured call (parse, classify, route, shape) carries a **GBNF grammar** so the model can only emit syntactically valid output, which the harness then deserialises and validates. Backends (llama.cpp default; Ollama for benchmarking) are interchangeable; the harness selects based on detected hardware.

**When to use:** Every model interaction. Grammar-constrained decoding is the reliability mechanism for parse/clarify/route (spec requirement).

**Trade-offs:** Grammars add authoring effort and can slightly constrain phrasing quality, but they eliminate parse failures and make outputs trustworthy enough to auto-file. The trait indirection costs nothing at runtime and buys model-agnostic experimentation.

**Example:**
```rust
trait LlmBackend {
    fn classify(&self, item: &str, g: &Gbnf) -> Result<Classification>;
    fn parse_when(&self, phrase: &str, g: &Gbnf) -> Result<DeferUntil>;
    fn embed(&self, text: &str) -> Result<Vec<f32>>;
    fn synthesise(&self, ctx: &Synthesis, g: &Gbnf) -> Result<String>;
    fn available(&self) -> Availability; // drives graceful degradation
}
```

### Pattern 3: CRDT-ready item model via merge-envelope, without building sync

**What:** Make the data model *mergeable in principle* now, defer the merge engine. Two concrete commitments do almost all the work:
1. **Stable, globally-unique IDs** for every item (UUID/ULID, generated client-side — never DB autoincrement). Use a `(actor_id, counter)` Lamport-style stamp on each *change*, so any future merge has the causal identity it needs.
2. **An append-only op log** where every mutation is a small, idempotent, commutative-friendly operation (`set_field`, `add_to_list`, `set_status`) carrying that stamp — rather than only mutating rows in place. The current single-device store is a *materialised view* folded from the log.

Designing for idempotency from the start — every op safe to apply twice, carrying actor-id-plus-counter identity — is exactly the recipe the local-first literature recommends. You do **not** ship a sync transport, relay, or cross-device merge this milestone; you just ensure nothing in the schema would force a rewrite to add them. When sync arrives, the op log becomes the sync unit and a CRDT library (Automerge/Loro) folds the log instead of your simple reducer.

**When to use:** From day one for the store; never build the transport this milestone (explicitly out of scope).

**Trade-offs:** The op-log + materialised-view discipline is modestly more code than mutating rows directly, and you carry per-change metadata you don't yet "use". In return, mobile + E2E-encrypted sync becomes *additive* (swap the reducer for a CRDT fold + add a transport) instead of a migration. Avoid the over-build trap: do **not** adopt a full CRDT engine now — it adds document-size, GC, and snapshot concerns you don't need on one device. Keep the envelope; defer the engine.

**Example:**
```rust
struct Op { id: Ulid, actor: ActorId, counter: u64, target: ItemId, change: Change }
// Today: fold ops with a trivial last-writer-wins reducer (single actor, no conflict)
// Later: feed the same ops into Automerge/Loro for real concurrent merge
```

### Pattern 4: Inspectable multi-layer memory (artifacts, not weights)

**What:** "Learning" never touches model weights. Override reasons are *routed* by the harness to the layer they inform, and that layer is a structured, readable artifact:

| Override reason signal | Routes to artifact |
|------------------------|--------------------|
| "too fried for deep work" | energy model (in weighting heuristics) |
| "this is actually more urgent" | horizon weighting / leverage math |
| "blocked, waiting on Sarah" | a missed dependency → Waiting For item |
| "rather be with my kids" | values weight (raises it) |
| "I keep not doing the hard thing" | failure-mode signal → push-back exemplar |

The four memory layers (stable **traits** · recurring **patterns** · current **loads** · explicit **commitments**) are distinct artifacts so they decay/update at different rates — loads churn daily, traits are near-stable. The dossier is co-edited and portable; the user can read what was learned and correct it.

**When to use:** Always — this is the differentiator and the anti-sycophancy/anti-drift mechanism (stated values stored separately from observed behaviour so the gap can surface).

**Trade-offs:** Slower to "feel smart" than embedding-soup memory, but inspectable, correctable, portable, and immune to silent drift. Routing logic is deterministic harness code; only the periodic *synthesis* of patterns calls the LLM — and never inside the daily loop.

## Data Flow

### The daily loop (capture → clarify → organize → surface → override → learn)

```
[any frontend]
     │ capture (instant, immutable inbox item, NO model)
     ▼
 Item store (inbox) ──► Clarify/Router ──LLM(classify+parse, grammar)──► derived items
     │                        │ confidence-gated: auto-file obvious / queue ambiguous
     │                        ▼
     │                 GTD store (lists = views over items)
     │                        │  (+ embeddings written to vector index)
     ▼                        ▼
 Tickler sweep (daily) ──► resurfaces due items into inbox
                              │
                              ▼
                    Surface/Decision engine
                    gather candidates (ctx/time/energy) ─ deterministic
                    rank w/ weights + dossier            ─ deterministic
                    ──LLM(shape into 2–3 day-shapes + why)──►  options
                              │
              ┌───────────────┴────────────────┐
        choose option                    OVERRIDE ("X instead, because Y")
              │                                 │  ≤ one sentence (hard constraint)
              └───────────────┬────────────────┘
                              ▼
                    Learning/Dossier router
                    route reason → artifact (weights/energy/values/exemplar/dep)
                              │  (periodic synthesis may call LLM — not in-loop)
                              ▼
                    updated artifacts feed TOMORROW'S surface
```

### Key data flows

1. **Capture is always synchronous and model-free.** Frontend → immutable inbox item → return. Clarify happens asynchronously after, so offline/model-down never blocks capture.
2. **The router only writes derived items.** Original captures are immutable; auto-filed items land on a "filed since last review" list with one-tap recategorise (the trust guardrail).
3. **The override reason is the gold.** It flows Surface → Learning router → a specific artifact, and that artifact flows back into the *next* surface as weights + few-shot exemplars. This is the only loop that must work even if everything else fails.
4. **Embeddings are write-time, search is read-time.** On item create/update the harness calls `embed` and stores the vector in sqlite-vec; search and note auto-linking query it — fully offline.

## Scaling Considerations

This is a single-user, single-device (this milestone) app, so "scale" means *one person's lifetime corpus + future device count*, not concurrent users.

| Scale | Architecture adjustments |
|-------|--------------------------|
| Day one → ~1 yr corpus | SQLite + sqlite-vec handle this trivially; no changes. The 7–8B local model is the constraint, not the store. |
| Multi-year corpus | Op-log compaction / snapshotting (fold old ops into a checkpoint). Periodic vector index rebuild. Curated-absorption policy (retain selectively) keeps the corpus from bloating. |
| Add mobile + sync (later milestone) | Op log becomes the sync unit; swap the LWW reducer for a CRDT fold (Automerge/Loro); add E2E-encrypted transport + relay storing only blobs. Additive because of Pattern 3. |
| Depth-layer synthesis quality | The 7–8B model is the weak link for deep dossier synthesis. Deferred decision (spec §6): scheduled larger quantized local model, or consented redacted remote. Out of scope this milestone — but keep synthesis behind the harness boundary so it's swappable. |

### Scaling priorities

1. **First bottleneck: local model latency/quality**, not the database. Mitigate with grammar-constrained decoding (reliable small-model output) and hardware-aware backend selection.
2. **Second bottleneck: op-log growth** over years. Mitigate with snapshot/compaction — designed for, not built, this milestone.

## Anti-Patterns

### Anti-Pattern 1: Letting the LLM run the loop

**What people do:** Build an agent that decides what to do next, calls tools, re-plans — the model is the control flow.
**Why it's wrong:** Non-determinism compounds, it's unauditable, expensive, and it breaks graceful degradation (no model = no app). It directly violates the product's spine.
**Do this instead:** Deterministic harness owns the loop; LLM is a validated call at named decision points (Pattern 1).

### Anti-Pattern 2: Embedding-soup memory

**What people do:** Dump everything into a vector store and call similarity search "memory".
**Why it's wrong:** Not inspectable, not correctable, drifts silently, conflates stable traits with momentary loads, and makes anti-sycophancy (values-vs-behaviour gap) impossible to express.
**Do this instead:** Structured multi-layer artifacts the user can read and edit (Pattern 4). Use embeddings for *search*, not for *the model of you*.

### Anti-Pattern 3: Mutating rows in place with DB-assigned IDs

**What people do:** Standard CRUD with autoincrement primary keys and in-place updates.
**Why it's wrong:** Guarantees a painful rewrite when sync arrives — autoincrement IDs collide across devices and in-place mutation has no causal identity to merge.
**Do this instead:** Client-generated stable IDs + append-only idempotent op log folded into a materialised view (Pattern 3). Costs little now, saves a rewrite later.

### Anti-Pattern 4: Adopting a full CRDT engine on day one

**What people do:** Reach for Automerge/Loro immediately "to be safe".
**Why it's wrong:** On a single device it adds document-size overhead, GC, snapshotting, and migration concerns for a merge capability you aren't using yet — over-building the explicitly-out-of-scope sync.
**Do this instead:** Keep the merge-ready envelope (IDs + op log), defer the engine until the sync milestone (Pattern 3, trade-offs).

### Anti-Pattern 5: Capture that blocks on the model

**What people do:** Run classification inline during capture so the item is "filed" immediately.
**Why it's wrong:** Breaks offline capture and the "get it out of your head in one move" promise the instant the model is busy or absent.
**Do this instead:** Capture writes an immutable inbox item synchronously; clarify runs after, asynchronously, model permitting.

## Integration Points

### External services

| Service | Integration pattern | Notes |
|---------|---------------------|-------|
| Local LLM runtime (llama.cpp) | In-process or Tauri Rust sidecar; GBNF grammars per call | Default backend. Bundled GGUF model. CPU+GPU hybrid; speculative decoding optional. |
| Ollama (alt backend) | HTTP to localhost daemon | For benchmarking the *same* harness verbs across models/machines — satisfies the hardware-aware experimentation requirement. |
| Cloud depth model | Explicitly **out of scope** this milestone | Deferred (§6). If ever added, must go behind the harness boundary with explicit consent + redaction. |

### Internal boundaries

| Boundary | Communication | Notes |
|----------|---------------|-------|
| UI ↔ Harness | Tauri commands (IPC) | UI is dumb; all logic in Rust harness. |
| Harness ↔ LLM | `LlmBackend` trait, grammar-constrained, validated output | The single, swappable, inspectable model boundary. |
| Harness ↔ Store | Op-log writes + view queries | All mutation goes through the op log; lists are views. |
| Store ↔ Vector index | Write-time embed, read-time query | sqlite-vec co-located in the same SQLite file — no separate vector DB. |

## Suggested Build Order (dependency-driven)

Maps cleanly onto the spec's phases, but the *dependency* order is what matters for the roadmap:

1. **Store foundation first.** Unified item model + op-log envelope + materialised-view reducer + GTD list views. Everything sits on this; the CRDT-readiness decisions must be made here before any feature locks the schema. (Enables all downstream work; blocks nothing once done.)
2. **Capture pipeline + tickler.** Pure deterministic, no model dependency — delivers immediate, offline GTD value and starts generating corpus. (Depends on: store.)
3. **LLM harness boundary + grammar-constrained backend.** Stand up the `LlmBackend` trait with the llama.cpp default before any model-using feature, so clarify/surface/embed all consume one stable interface. (Depends on: store for context assembly; blocks clarify/surface/search.)
4. **Clarify/Router + search/embeddings.** First model-using features; both ride the harness boundary. Confidence-gating + the "filed since last review" guardrail land here. (Depends on: store + harness.)
5. **Surface/Decision engine.** The front door and the spec's stated "next artifact" — but it depends on lists existing and the harness being able to shape options. Build the deterministic gather/rank first, then the LLM shaping. (Depends on: store, harness, clarify.)
6. **Learning/Dossier router + memory artifacts.** Closes the loop; needs the surface to produce overrides to route. Start with deterministic routing into weights/exemplars; the LLM pattern-synthesis is last and runs *outside* the daily loop. (Depends on: surface producing override signals.)
7. **AI-assisted reviews (weekly/monthly).** Re-readable artifacts built on the accumulated corpus; naturally last because they synthesise everything prior. (Depends on: all of the above + corpus.)

The ordering rationale: **deterministic substrate before model, model boundary before model features, and the override-learning loop last because it consumes the surface's output.** Capture+tickler deliberately ship before any AI so the product is "useful day one" and generating the corpus the depth layer needs.

## Sources

- [Local-first software: You own your data (Ink & Switch)](https://www.inkandswitch.com/essay/local-first/) — foundational local-first principles; single-device data structures swappable for CRDTs.
- [Local-First Apps in 2025: CRDTs, Replication, Offline Sync (debugg.ai)](https://debugg.ai/resources/local-first-apps-2025-crdts-replication-edge-storage-offline-sync) — idempotent op envelopes, actor-id+counter identity.
- [Using CRDTs + Sync as a Database (Patrick Jackson)](https://jackson.dev/post/crdts_as_database/) — single-user model objects vs CRDT swap.
- [Yjs vs Automerge vs Loro — CRDT Libraries 2026 (PkgPulse)](https://www.pkgpulse.com/guides/yjs-vs-automerge-vs-loro-crdt-libraries-2026) — library selection; defer-the-engine reasoning.
- [Automerge: Modeling Data (cookbook)](https://automerge.org/docs/cookbook/modeling-data/) — document granularity guidance; op-log as sync unit.
- [Conductor: Deterministic orchestration for multi-agent AI workflows (Microsoft)](https://opensource.microsoft.com/blog/2026/05/14/conductor-deterministic-orchestration-for-multi-agent-ai-workflows/) — deterministic, inspectable orchestration over agentic loops.
- [Beyond the Agentic Loop: The Orchestrator Pattern (Stackademic)](https://stackademic.com/blog/beyond-the-agentic-loop-the-orchestrator-pattern-for-multi-agent-systems) — LLM picks at a point, deterministic code executes; compounding-failure math.
- [Grammar and Structured Output — llama.cpp (DeepWiki)](https://deepwiki.com/ggml-org/llama.cpp/8.1-grammar-and-structured-output) — GBNF grammar-constrained decoding.
- [llama.cpp grammars README](https://github.com/ggml-org/llama.cpp/blob/master/grammars/README.md) — token masking for valid-only output.
- [Local Vector Search with llama.cpp Embeddings and sqlite_vec (timestretch)](https://www.timestretch.com/2025/05/26/local_vector_search_with_llama_cpp_embeddings_and_sqlite_vec.html) — offline embedding + vector store pattern.
- [How sqlite-vec Works (Stephen Collins)](https://medium.com/@stephenc211/how-sqlite-vec-works-for-storing-and-querying-vector-embeddings-165adeeeceea) — SQL-native KNN, no separate vector DB.
- [Why I Chose Tauri for a Local LLM App (codenote)](https://codenote.net/en/posts/tauri-cross-platform-app-with-local-llm/) — Tauri memory footprint for local-LLM desktop apps; Rust sidecar for model process management.

---
*Architecture research for: local-first GTD + inspectable AI-companion desktop app*
*Researched: 2026-06-14*
