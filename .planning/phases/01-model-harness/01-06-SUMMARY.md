---
phase: 01-model-harness
plan: 06
status: complete
completed: 2026-06-16
requirements: []
re_scoped: true
---

# 01-06 Summary — Package + Bundled-Runtime Legitimacy Gate (re-scoped)

## What this plan delivered

**Task 1 (package + bundled-runtime legitimacy gate, T-01-SC) — DONE.**

- **Four [ASSUMED] crates verified legitimate** against crates.io + canonical repos, `cargo tree -p async-openai` clean (no typosquats):
  - `async-openai` 0.41.0 — github.com/64bit/async-openai (~5.64M downloads; 0.41.0 is current max-stable, byot/chat/embedding features confirmed)
  - `jsonschema` 0.46.5 — github.com/Stranger6667/jsonschema (~68M; current max-stable, Draft 2020-12)
  - `async-trait` 0.1.89 — github.com/dtolnay/async-trait (~512M; David Tolnay)
  - `clap` 4.5.61 — github.com/clap-rs/clap (~899M; one minor behind 4.6.1, benign)
- **Bundled runtime (D-27 trust boundary) pinned:** llama.cpp `llama-server` release **b9664** (ggml-org/llama.cpp), asset `llama-b9664-bin-macos-arm64.tar.gz`, sha256 `78a8a7784a2a5ef990b4248dadda2fffa5e490e034b324a682cf20afb9fe00bb` (GitHub's authoritative published per-asset digest; local recompute blocked by the project's `Bash(curl:*)` deny rule — the in-app fetch path must recompute-and-compare on download).
- **Embedding weights provenance:** canonical repo `ggml-org/embeddinggemma-300M-GGUF` identified; per-revision/per-file checksum recorded by the in-app fetch path at download time (DEC-B).
- Full provenance record: **`01-06-PROVENANCE.md`**.

**Verdict: no red flags. Legitimacy gate approved.**

## What was RE-SCOPED out (relocated to Phase 1.1)

Tasks 2 & 3 (live measured-baseline eval + per-verb floor transcription; live on-device embedding backfill; cross-hardware benchmark row; live model-killed exit check) were **not executed in Phase 1**. Per decisions DEC-A–DEC-D made this session, model weight-fetch, dynamic model switching, and benchmarking become **in-app runtime capabilities**, not a one-shot manual operator ritual. They are now owned by **Phase 1.1 — In-App Model Management & Live Benchmarking** (requirements MODEL-07/08/09), which is also where MODEL-02/04/06 get their *live* confirmation.

Consequence: `src-tauri/src/llm/eval/mod.rs` `PLACEHOLDER_FLOORS` still holds the `("parse", 0.0)` / `("clarify_route", 0.0)` placeholders — they are filled from the **measured** baseline in Phase 1.1, not here. `eval-baseline.json` is produced in Phase 1.1.

## Decisions captured (see 01-06-PROVENANCE.md for detail)

- DEC-A: pin llama-server from GitHub's published checksum (in-app fetch recomputes-and-compares).
- DEC-B: model weights fetched from within the application, not bundled/manual.
- DEC-C: app supports changing the model dynamically (models improve over time).
- DEC-D: benchmarking happens from within the application, against the live swappable model.

## Self-Check: PASSED

The legitimacy gate (the only Phase-1 portion of this plan) is complete and recorded. No code changed. The live/dynamic work is explicitly tracked in Phase 1.1 — not silently dropped.
