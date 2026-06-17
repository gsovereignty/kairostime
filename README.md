# Kairostime

A local-first, sovereign daily companion that answers one question well, every day,
for life: **what should I do today — and why?**

It is a GTD engine (capture → clarify → organize → reflect → engage) fused with a
companion layer that learns who you are by watching what you actually do — especially
the times you override its suggestions and say *why*. It runs entirely on your own
hardware; the model-of-you never leaves the device in readable form.

> **Core value:** The morning surface reliably produces 2–3 qualitatively different
> day-shapes, each carrying a truthful "why" (task → project → area → what you said
> matters), and captures the one-sentence override that feeds tomorrow's answer.
> The override reason is the gold; the learning signal is what you did instead, and why.

---

## ⏸️ Paused — how to pick this back up

**Work is paused at the start of Phase 1.1 execution.** Planning for the phase is
complete; no implementation code has been written yet for it.

**To resume, run:**

```
/gsd-execute-phase 1.1
```

### Read this before you resume — Phase 1.1 is checkpoint-dense

All four Phase 1.1 plans are `autonomous: false` and carry **blocking human-verify
checkpoints**. Several fire on the first or second task and need live action *on your
machine* — they cannot be done by a sandboxed agent. Expect to be hands-on:

| Plan | What it builds | Human-verify gate(s) you'll hit |
|------|----------------|---------------------------------|
| **01.1-01** | Bundled `llama-server` sidecar (lazy spawn / health-poll / kill) | T2 (blocking): confirm `tauri-plugin-shell` crate legitimacy **before install**. T4 (blocking): launch the **notarized** bundled sidecar (Tauri #11992 macOS risk) |
| **01.1-02** | Runtime weight fetch with sha256 verify-before-use | T1 (blocking, *first task*): confirm fetch-crate legitimacy (`sha2`, `hf-hub` — note RC, `reqwest`, `futures-util`, `tokio-util`) **before install** + pick fetch path (hf-hub vs reqwest+sha2) |
| **01.1-03** | Promote eval engine to `run_eval()` lib fn | T2/T3: **live** Qwen2.5-7B run to calibrate `PLACEHOLDER_FLOORS`; live dim-512 EmbeddingGemma backfill; re-confirm capture works with the model runtime killed |
| **01.1-04** | `manager.rs` switch pipeline + Tauri commands + `ModelsPanel.tsx` | T4: **live** fetch → verify → switch → gate-on-switch |

**Open decision from the last session** (asked but not yet answered): *how to dispatch
the executors.* The recommendation was **sequential subagents on the current branch**
(one opus executor per plan in dependency order, no worktrees) rather than the command's
default parallel-worktree mode — because the early blocking checkpoints make
checkpoint→continuation across worktrees fragile. The config still has
`use_worktrees: true`, so you'll be asked again on resume.

### Environment gotcha
A stray Homebrew `/usr/local/bin/cargo-clippy` (rustc 1.71.1) shadows the rustup clippy
on `PATH`. Run `cargo clippy` via the rustup toolchain bin until that's removed.

---

## Where we are

- **Milestone:** v1.0 — **10 of 14 plans complete (~29%)**, 2 of 7 phases done.
- **Branch:** `plan/phase-01.1-model-management`
- **Phase 0 — Deterministic Foundation:** ✅ complete (CRDT-ready op-log store,
  model-free capture incl. global-hotkey popup + on-device voice, deterministic tickler
  sweep, journal + values/behavior substrate seed).
- **Phase 1 — Model Harness:** ✅ complete (one swappable OpenAI-compatible `LlmBackend`
  trait, GBNF/JSON-Schema constrained parse + clarify/route verbs with a value-accuracy
  scorer, dim-512 embeddings via sqlite-vec, pure adoption eval gate, graceful
  degradation, and a package/runtime legitimacy gate — `llama-server b9664` pinned &
  checksummed; see `.planning/phases/.../01-06-PROVENANCE.md`).
- **Phase 1.1 — In-App Model Management & Live Benchmarking:** ⏳ planned, not started
  (the resume target above).

Authoritative live state lives in **`.planning/STATE.md`**; the full plan-by-plan
breakdown and decision log are in **`.planning/ROADMAP.md`** and **`.planning/PROJECT.md`**.

### Pending end-of-phase human-verifies carried forward
- 00-02: whisper-rs package-legitimacy check before `--features whisper`; live hotkey
  popup + mic→STT verbatim run (checklist in `00-02-SUMMARY.md`).
- 00-04: live journal GUI smoke (`cargo tauri dev`); hosted run of `docs-check.yml`.

---

## What's next (roadmap)

| Phase | Title | Delivers |
|-------|-------|----------|
| **1.1** ⏳ | In-App Model Management & Live Benchmarking | Runtime model fetch/swap with provenance-checked downloads, in-app benchmarking → measured eval floors, live confirmation of MODEL-02/04/06/07/08/09 |
| 2 | Clarify & Organize | Model-driven inbox clarification, confidence-gated auto-filing with trust guardrail, the seven GTD lists as views, tagging, offline semantic note search |
| 3 | The Daily Surface | The front door: 2–3 day-shapes with their leverage-chain "why", context/time/energy filtering, the one-sentence override |
| 4 | Learning Engine & Reviews | Override-reason routing into inspectable artifacts, a correctable learning view, trust-ramp calibration, AI-assisted weekly/monthly reviews |
| 5 | Companion Wake-Up | Mature dossier, charter to disagree (values-vs-behavior gap), grounded proactive surfacing, persona continuity, notes knowledge graph |

---

## Tech stack

Rust + Tauri 2 harness (owns the loop, persistence, CRDT seam, embeddings, model HTTP
client) with a React WebView frontend. SQLite (rusqlite + sqlite-vec, one-file portable)
backs a unified CRDT-ready "item with a type" store. The LLM boundary is a single
OpenAI-compatible HTTP seam (`/v1/chat/completions`, `/v1/embeddings`) so the model and
hardware are config, not code — default backend is a bundled `llama-server` (GGUF),
with EmbeddingGemma for on-device embeddings. See **`CLAUDE.md`** for the full stack
rationale, version pins, and what-not-to-use guardrails.

## Running locally

```bash
npm install            # frontend deps
npm run tauri dev      # run the desktop app (cargo tauri dev)
npm run tauri build    # produce a bundle

# Rust harness (from src-tauri/)
cargo test             # model-free suite — downloads nothing
cargo run --bin eval -- --stub   # offline eval/benchmark dry run
```

## Project layout

```
src/            React WebView UI (components, App.tsx)
src-tauri/      Rust harness — llm/ (boundary, eval, embed, availability), commands/, bin/eval.rs
docs/           Retention policy and supporting docs
.planning/      GSD workflow state — the source of truth for resuming:
  PROJECT.md      Core value, requirements, key-decisions log
  ROADMAP.md      Phases, per-plan breakdown, progress table
  STATE.md        Live position, velocity, accumulated decisions, blockers
  REQUIREMENTS.md Requirement IDs (MODEL-xx, DATA-xx, CAP-xx, …)
  phases/         Per-phase PLAN.md / SUMMARY.md / CONTEXT / RESEARCH / PROVENANCE
CLAUDE.md       Project + tech-stack instructions for the AI workflow
```

This project is managed with the **GSD (Get-Shit-Done)** workflow. The planning
artifacts under `.planning/` are current; resuming via `/gsd-execute-phase 1.1` will
reload them automatically.
