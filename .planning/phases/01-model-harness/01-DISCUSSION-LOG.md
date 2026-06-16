# Phase 1: Model Harness - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-06-15
**Phase:** 1-model-harness
**Areas discussed:** Eval set & adoption gate, Degradation UX, Backend & on-device defaults, Phase-1 scope & benchmark runner

---

## 2026-06-16 follow-up — Bundled local-model runtime (sidecar) → D-21..D-27

> Triggered mid-execution (5/6 plans done). Goal: ship a "just works" app without manual server
> starts, before re-planning the remaining 01-06. Captured as D-21..D-27; revises D-02/D-03.

### Bundled runtime / fate of MLX (D-22/D-23)
| Option | Description | Selected |
|--------|-------------|----------|
| llama.cpp default, MLX optional external | Bundle self-contained llama-server (Metal); gen+GBNF+embeddings in one binary; MLX = optional external `/v1` | ✓ |
| Bundle both llama.cpp + MLX | Honors D-02 literally, but mlx-lm (Python) is heavy/fragile to package as a sidecar | |
| MLX only | Apple-fastest, but Python packaging burden + loses mature GBNF | |

### Model weights delivery (D-24)
| Option | Description | Selected |
|--------|-------------|----------|
| Fetch on first run (checksum + progress) | Light bundle, pinned/verifiable provenance, on-device | ✓ |
| Ship weights in the bundle | Offline from install, but multi-hundred-MB bundle + re-ship per update | |
| User supplies weights path | Lightest build, breaks "just works" UX | |

### Server lifecycle (D-26)
| Option | Description | Selected |
|--------|-------------|----------|
| Lazy spawn on first AI use, keep warm | Instant launch, capture stays model-free until AI used | ✓ |
| Eager spawn on app launch | AI ready immediately, slower start + RAM always resident | |
| Lazy + idle shutdown | Most RAM-friendly, recurring cold-start latency | |

### External-backend override (D-25)
| Option | Description | Selected |
|--------|-------------|----------|
| Sidecar default, external override allowed | Preserves D-04 + cross-{model,backend,hardware} benchmarking; MLX benchmarkable | ✓ |
| Sidecar only | Simplest, kills experimentation flexibility | |

**New trust boundary noted (D-27):** bundled `llama-server` binary + fetched weights extend the
blocking-human legitimacy gate (T-01-SC) to binary/weight provenance + checksums.

---

## Eval set & adoption gate (MODEL-04)

### Eval task coverage
| Option | Description | Selected |
|--------|-------------|----------|
| parse + clarify/route | Structured decision-point verbs Phase 2 consumes; embedding measured separately | ✓ |
| parse only | Narrowest; just NL→item | |
| All verbs incl. day-shape synthesis | Also covers Phase 3 synth verb (not yet built) | |

### Eval data sourcing
| Option | Description | Selected |
|--------|-------------|----------|
| Hand-authored gold fixtures | Curated version-controlled JSONL, input→expected output | ✓ |
| Synthetic-generated, human-reviewed | Scales faster, risks distribution drift | |
| Defer to real captures (Phase 2) | Lighter now, but can't gate adoption this phase | |

### Value accuracy definition
| Option | Description | Selected |
|--------|-------------|----------|
| Field-level correctness vs gold | Per-field match w/ normalization, automatable | ✓ |
| Whole-item exact match | All-or-nothing per example | |
| Human-judged semantic rating | Faithful but not automatable in CI | |

### Adoption gate
| Option | Description | Selected |
|--------|-------------|----------|
| Hard floor + no-regression | Clears per-verb floor AND beats/ties incumbent | ✓ |
| Hard per-verb threshold only | Floor only; lets worse-than-incumbent through | |
| Comparative vs current default only | No absolute floor for the first model | |

**Notes:** Eval fixtures are the "gold" of the phase — small but trustworthy. Floor values derived from measured baselines (Claude's discretion).

---

## Degradation UX (MODEL-05)

### How model-absent is surfaced
| Option | Description | Selected |
|--------|-------------|----------|
| Quiet persistent indicator | Unobtrusive "model-free" status, no nag | ✓ |
| One-time dismissible banner | Inform once, then quiet | |
| Fully silent | No indication at all | |

### Model-dependent UI when absent
| Option | Description | Selected |
|--------|-------------|----------|
| Hide model affordances, GTD stays full | Capture/lists/tickler/journal unchanged; degrade not break | ✓ |
| Show disabled with explanation | Visible-but-disabled + tooltip | |
| Decide per-feature later | Defer to consuming phases | |

### availability.rs shape
| Option | Description | Selected |
|--------|-------------|----------|
| Reachability + change events | Reports state AND emits "model returned" event for catch-up | ✓ |
| Cached status with periodic probe | TTL-cached flag | |
| On-demand boolean probe | Lightest, no recovery signal | |

**Notes:** Must preserve Phase 0 invariant — capture works with the model process killed.

---

## Backend & on-device defaults (MODEL-01/06)

### Default backend
| Option | Description | Selected |
|--------|-------------|----------|
| Ollama default, llama-server documented | Easiest dev model-swap | |
| llama.cpp llama-server as the one default | Reference impl, best grammar control | |
| No bundled default | Purest agnosticism, worse first-run | |
| **Other (user): MLX as default to target, llama.cpp Metal as grammar-constrained fallback** | Apple-Silicon-native fast path behind same /v1 boundary | ✓ |

### Default transport
| Option | Description | Selected |
|--------|-------------|----------|
| HTTP /v1 via async-openai | backend = URL + model name in config; trivial swap | ✓ |
| In-process llama-cpp-2 | No subprocess, but recompile per backend | |
| Both from day one | Premature | |

### Embedding dimension (EmbeddingGemma 308M q4, Matryoshka)
| Option | Description | Selected |
|--------|-------------|----------|
| 256 | Smallest index/RAM | |
| 512 | Higher fidelity, ~2x index | ✓ |
| 768 (full) | Max quality, largest | |

### Remote backend allowed this phase?
| Option | Description | Selected |
|--------|-------------|----------|
| On-device only this phase | Consent+redaction deferred; privacy invariant trivially true | ✓ |
| Allow remote behind consent flag | Guards an unredacted path; redaction is deferred | |
| Allow remote with loud warning | Opens privacy hole before redaction exists | |

**User's choice (backend):** Free-text — "Investigate MLX models because I'm developing on Apple Silicon", then clarified: **MLX as the default backend to target, with llama.cpp Metal as the grammar-constrained fallback.**
**Notes:** MLX sits behind the unchanged /v1 boundary (CLAUDE.md: "just another backend, no harness change"). Caveat flagged: MLX constrained-decoding maturity is unverified — hence the llama.cpp-Metal fallback for structured verbs, and an explicit research/spike task to verify MLX constrained decoding + benchmark MLX vs llama.cpp-Metal on Apple Silicon. Ollama retained as a dev/benchmark swap.

---

## Phase-1 scope & benchmark runner (MODEL-02/03)

### Done line
| Option | Description | Selected |
|--------|-------------|----------|
| Harness only, proven via eval/benchmark | No feature wiring; verbs exercised by eval harness | ✓ |
| Also wire parse into capture/clarify UI | Pulls Phase 2 scope forward | |
| Boundary + embed only, defer eval/benchmark | Guts the phase requirements | |

### Embedding path depth
| Option | Description | Selected |
|--------|-------------|----------|
| Embed verb + one-shot backfill into sqlite-vec | Proves on-device storage path; search stays Phase 2 | ✓ |
| Embed verb only, no writes | Storage path unproven | |
| Full pipeline: live hooks + search | Overlaps Phase 2 | |

### Benchmark runner form
| Option | Description | Selected |
|--------|-------------|----------|
| CLI subcommand → table + JSON report | Inspectable, version-controllable, operator-facing | ✓ |
| In-app benchmark screen | More build effort, wrong audience | |
| CI assertion only | Gate but no exploratory comparison | |

### Structured-decoding mechanism
| Option | Description | Selected |
|--------|-------------|----------|
| GBNF per verb + jsonschema backstop | Most reliable; where llama.cpp-Metal fallback shines; pin recent build | ✓ |
| JSON-schema response_format only | Flaky on llama.cpp /v1; uneven across backends | |
| JSON-schema where supported, GBNF fallback | Most robust coverage, more branching | |

**Notes:** Pin a recent llama.cpp build (bugs #11988/#11847); never set grammar + json_schema simultaneously.

---

## 2026-06-16 (2nd session) — Build the bundled auto-fetching sidecar → D-28..D-35

> Triggered mid-execution-attempt of 01-06. User directive: build the bundled sidecar that
> D-21..D-27 committed to but deferred — the app fetches whatever it needs; users cannot be asked
> to install separate packages. Routed: discuss → plan (re-scope Phase 1 with a new build plan;
> 01-06 re-scoped to verify against the sidecar). Default chat-model grounded via web research
> (InsiderLLM structured-output guide, SitePoint/Local-AI-Master 2026 local-LLM comparisons).

### Default chat model (D-28)
| Option | Description | Selected |
|--------|-------------|----------|
| Qwen2.5-7B-Instruct Q4_K_M (~4.4GB) | Strongest small-model structured/JSON + instruction-following; great GBNF; comfortable on Apple-Silicon unified memory | ✓ |
| Qwen2.5-3B-Instruct (~2GB) | Faster fetch, low RAM, slightly lower ceiling on hard clarify/route | |
| Gemma-3-4B-Instruct (~3GB) | Pairs with EmbeddingGemma (one family); structured edge behind Qwen in 2026 | |
| Benchmark picks it | Default Qwen-7B but let the 01-06 gate decide | (folded into D-28) |

**Quant:** Q4_K_M selected (standard quality/size balance); Q5_K_M / Q8_0 = documented fallbacks if Q4 fails the per-verb floors.

### First-run download UX (D-29)
| Option | Description | Selected |
|--------|-------------|----------|
| Background + quiet progress | App usable model-free; extend ModelFreeIndicator to "preparing model — X%" | ✓ |
| Blocking modal with progress | shadcn Dialog+Progress blocks AI until done; interrupts flow | |
| Explicit opt-in prompt first | Confirm ~4.4GB before downloading | |

### Offline / failure at first use (D-30)
| Option | Description | Selected |
|--------|-------------|----------|
| Stay model-free, auto-retry later | Reuse D-17 degradation; indicator notes "will prepare when online"; no error wall | ✓ |
| Surface a manual Retry affordance | Same fallback + explicit Retry button | |

### Binary delivery (D-31)
| Option | Description | Selected |
|--------|-------------|----------|
| Bundle prebuilt, fetch only weights | Pinned llama-server (Metal) in signed app via externalBin; checksum at build time; avoids Gatekeeper block on downloaded executables | ✓ |
| Fetch binary too on first run | Smallest bundle, but unsigned downloaded executable hits macOS Gatekeeper | |
| Build from source at package time | Max provenance, heavier CI | |

### Bundled-binary arch scope (D-32)
| Option | Description | Selected |
|--------|-------------|----------|
| Apple Silicon (arm64) only | aarch64-apple-darwin + Metal; matches dev machine + D-22 + desktop-first | ✓ |
| + Intel macOS | Adds x86_64 CPU build + non-Metal perf path | |
| macOS + Windows + Linux | Full matrix; premature for single-user desktop milestone | |

### Readiness detection (D-33)
| Option | Description | Selected |
|--------|-------------|----------|
| Poll /health, reuse availability seam | Purpose-built readiness; flips availability.rs → Reachable + "model returned" event | ✓ |
| Poll /v1/models | Confirms API surface live; heavier, later-ready | |

**Notes:** Port = OS-assigned ephemeral (config-overridable per D-25); warm-keep timer = planner discretion within D-26 lifecycle.

### Spawn/health failure behavior (D-34)
| Option | Description | Selected |
|--------|-------------|----------|
| Unified model-free degradation | Any failure → Unavailable + ModelFreeIndicator; capture/GTD keep working; bounded auto-retry | ✓ |
| Degrade + diagnostic detail | Same + quiet "why" + retry action | |

### 01-06 re-scope (D-35)
Live-verify gates run against the bundled sidecar, not operator-started servers. New sidecar-BUILD plan sequenced before 01-06; 01-06 stays last.

---

## Claude's Discretion

- Concrete per-verb accuracy floor values (from measured baselines).
- Exact GBNF grammar contents and JSON-Schema backstop shapes per verb.
- Eval-set size and per-verb coverage breadth.
- Config file format/location for backend selection.
- Model warm-up / timeout / retry behavior behind the boundary.
- `llm/` internal file layout beyond the architecture-prescribed structure.
- UI placement of the quiet model-free indicator (reuse existing shadcn components).

## Deferred Ideas

- Wiring parse/clarify/route into UI + auto-filing — Phase 2.
- Live on-create embedding hooks + search querying — Phase 2.
- Day-shape synthesis verb + eval coverage — Phase 3.
- Remote inference + consent gate + redaction — deferred milestone.
- In-process llama-cpp-2 embedded inference — documented future variant.
- In-app benchmark GUI — considered, not chosen.
- Offline-capture backlog reprocessing — Phase 1 emits the event; consumer is Phase 2.
