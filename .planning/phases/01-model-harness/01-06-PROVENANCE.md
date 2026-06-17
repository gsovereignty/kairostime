# 01-06 — Package + Bundled-Runtime Legitimacy Provenance (Task 1 / T-01-SC)

**Recorded:** 2026-06-16
**Status:** Task 1 (legitimacy gate) — crates + binary verified. Weight pinning deferred to in-app fetch (see Decisions below).
**Source:** `/gsd-execute-phase 1`, Checkpoint 1, verified by orchestrator (no live model use).

## Crate legitimacy (the four [ASSUMED] crates)

`cargo tree -p async-openai` (rustup toolchain) showed a clean, standard transitive tree — no typosquat / unexpected dependency.

| Crate | Pinned (Cargo.toml) | Canonical repo | Total downloads | Verdict |
|-------|---------------------|----------------|-----------------|---------|
| async-openai | 0.41.0 (byot, chat-completion, embedding) | github.com/64bit/async-openai | ~5.64M | ✓ legitimate — 0.41.0 is current max-stable (pub 2026-06-04); enabled features exist |
| jsonschema | 0.46.5 | github.com/Stranger6667/jsonschema | ~68.1M | ✓ legitimate — current max-stable; Draft 2020-12 |
| async-trait | 0.1.89 | github.com/dtolnay/async-trait | ~512M | ✓ legitimate — current; maintainer David Tolnay |
| clap | 4.5.61 (derive) | github.com/clap-rs/clap | ~899M | ✓ legitimate — pub 2026-03-12 (latest is 4.6.1; one minor behind, benign) |

No red flags. **Approved.**

## Bundled runtime — llama.cpp `llama-server` (D-27 trust boundary)

| Field | Value |
|-------|-------|
| Repo | github.com/ggml-org/llama.cpp |
| Release tag | **b9664** (latest; published 2026-06-16) |
| Asset | `llama-b9664-bin-macos-arm64.tar.gz` |
| Size | 10,588,980 bytes |
| **sha256** | **`78a8a7784a2a5ef990b4248dadda2fffa5e490e034b324a682cf20afb9fe00bb`** |
| Checksum source | GitHub Releases API authoritative per-asset `digest` field (computed by GitHub's storage layer for the official ggml-org repo) |
| Caveat | NOT locally download-and-recomputed — the project's `Bash(curl:*)` deny rule blocks local fetch. The in-app fetch path MUST recompute on download and compare against this pin. |

## Model weights — provenance pending in-app fetch

Per the decisions below, model weights are no longer manually pre-downloaded/bundled; the application fetches them dynamically. Provenance (repo id + pinned revision + per-file sha256) is recorded by the in-app fetch path at download time, against these canonical sources:

| Role | Canonical repo (candidate) | Notes |
|------|----------------------------|-------|
| Embedding | `ggml-org/embeddinggemma-300M-GGUF` (~230K downloads) | EmbeddingGemma 308M q4 (D-08); same org as llama.cpp |
| Chat | (unspecified — selected dynamically) | Chosen via in-app model management; benchmarked in-app |

## Decisions captured this session (supersede part of 01-06's manual live-verify)

- **DEC-A:** Pin the llama-server binary from GitHub's published checksum (no local recompute required at pin time; in-app fetch recomputes-and-compares).
- **DEC-B:** Model **weights are fetched from within the application**, not manually pre-downloaded or statically bundled.
- **DEC-C:** The app must support **changing the model dynamically** (models improve over time) — model selection is a runtime app capability, not a build-time pin.
- **DEC-D:** **Benchmarking happens from within the application** (against the live, swappable model), not via a one-shot manual operator `cargo run --bin eval` ritual.

**Implication:** 01-06 Tasks 2–3 (manual operator-run live eval, backfill, benchmark) are superseded — their intent (MODEL-02 benchmark, MODEL-04 measured floors, MODEL-06 live backfill) moves to the in-app dynamic model-management + benchmarking capability, which is new scope beyond Phase 1's deferred sidecar increment. Needs replan, not execute-as-written.
