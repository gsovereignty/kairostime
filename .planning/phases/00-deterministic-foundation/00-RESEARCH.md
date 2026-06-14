# Phase 0: Deterministic Foundation - Research

**Researched:** 2026-06-14
**Domain:** Local-first CRDT-ready item store + model-free capture/tickler/journal substrate (Rust + Tauri 2 + SQLite, desktop)
**Confidence:** HIGH on stack and CRDT-envelope pattern (CLAUDE.md-locked + verified on crates.io); MEDIUM on STT engine selection (Claude's-Discretion, agent-discovered — gated below)

## Summary

Phase 0 scaffolds a greenfield Tauri 2 + Rust + SQLite desktop app and lays the **deterministic, model-free substrate** every later phase builds on. There is **no LLM anywhere in this phase**. The load-bearing decision is the data model: a unified "item with a type" store written exclusively through an **append-only `(actor, counter)` op log folded into materialized views**, with client-generated UUIDs and tombstone-only deletes. Getting this right once (Pitfall 2, HIGH recovery cost) is the entire point of the phase — a wrong call here is the rewrite the project exists to avoid.

On top of the store sit three deterministic, offline-always subsystems: a **capture pipeline** (global-hotkey popup, quick-text, on-device voice) that writes an immutable inbox synchronously and works with any model process killed; a **daily tickler sweep** that resurfaces due deferred items silently into the inbox while keeping soft tickler defers structurally distinct from hard calendar commitments; and a **silent journal + dossier-substrate seed** that stores re-readable entries and lays the provenance / versioning / values-vs-behavior schema foundations plus a written retain/evaporate policy (schema + policy only — no machinery).

**Primary recommendation:** Build store-first (item model + op log + materialized-view reducer + GTD views), then capture+tickler+journal as a single vertical Walking Skeleton: hotkey → popup → op-log write → materialized inbox view rendered in a shadcn list. Lock the merge envelope and the sqlite-vec co-location shape now; defer every CRDT engine, every model call, and all semantic search. Validate with an offline-with-model-killed capture test and a two-replica op-log merge-convergence test.

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Stack lock**
- **D-01:** Backend foundation = **Rust harness + Tauri 2 + SQLite (via `sqlx`)**, with the append-only op-log → materialized-view discipline as the write path (NOT in-place row mutation). Approved/locked.
- **D-02:** Frontend = **React + shadcn/ui**. Per the user's global rule, **reuse existing shadcn components — do not author new component primitives.**
- **D-03:** Vector store = **sqlite-vec, co-located inside the same SQLite file** as items. Phase 0 does **no** semantic search; this only locks the storage shape. The earlier 30-min spike is resolved in favor of sqlite-vec — do not re-open unless a blocker emerges.

**Capture frontends**
- **D-04:** Ship **all three** CAP-05 frontends this phase: **global hotkey + quick-text + on-device voice** (Whisper-class on-device STT). Voice is in scope. Hard invariant: every frontend writes the inbox synchronously and works with the model process killed.
- **D-05:** Global hotkey summons a **lightweight, always-on-top quick-capture popup** that takes the thought and vanishes — without requiring the main app to be focused.
- **D-06:** For voice, the **raw STT transcript IS the immutable capture** — lands verbatim as the append-only inbox item with **no model cleanup at capture time**. Storing the source audio blob was **not** chosen.

**Tickler resurfacing UX**
- **D-07:** Due deferred items found by the sweep are **silently re-inserted into the inbox, flagged 'resurfaced'** — visible on next inbox visit, no interrupting notification.
- **D-08:** Soft (reversible) **tickler defers** and **hard calendar commitments** are modeled as **distinct concerns** — NOT one `defer_until` field plus a soft/hard flag. They render and behave distinctly. (Both still live over the one unified item store.)
- **D-09:** The sweep runs **on first app-open each day (catch-up for a machine that was off) + a daily timer while open** — deterministic and resilient.

**Journal & substrate seed**
- **D-10:** Daily journal uses a **small hand-authored, deterministically-rotating set of gentle prompts** — model-free, honest, not generated slop.
- **D-11:** Journal is **always available to open**, plus **one gentle dismissible prompt once a day** (time-of-day = Claude's discretion; bias toward not nagging). Entries stored as plain re-readable artifacts — the only real corpus Phase 0 produces.
- **D-12:** Dossier/memory substrate = **schema + documented policy only — no machinery built.** Lay the expensive-to-retrofit foundations: (a) **provenance** (timestamp + source signal) on the model, (b) **versioning** so a newer belief supersedes an older one (op-log + tombstone discipline supplies most of this), (c) structural separation of **stated values vs observed behavior**. The **retain/evaporate policy is written down as a design artifact**. No retention sweep, no belief-writing.

### Claude's Discretion
- On-device STT model/engine selection for voice (e.g. whisper.cpp + a small quantized model) — constraint is on-device + model-free at capture.
- Exact item-type payload shapes and op-log reducer internals (LWW for single actor) — standard approaches per ARCHITECTURE.md.
- Time-of-day for the once-daily journal prompt.
- Concrete schema column/table layout for provenance, versioning, and the values-vs-behavior split.

### Deferred Ideas (OUT OF SCOPE)
- Storing source audio alongside voice transcripts (transcript is the immutable capture).
- Active retention/evaporation sweep (Phase 0 documents policy + lays schema only).
- Notification/OS-badge nudge on tickler resurface (Phase 0 = silent inbox insert).
- Full dossier/companion memory layer (Phase 5).
- Multi-device sync + real CRDT engine / Loro (deferred milestone — keep the envelope only).
- Any LLM/model use, clarify/auto-filing, semantic search, the morning surface, the learning engine.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| DATA-01 | "Item with a type" (task/note/project/reference/goal/fragment) sharing common fields + type-specific payload | Unified item table: shared columns + `payload JSON`; `kind` enum. See Architecture Patterns §Item Model. |
| DATA-02 | Client-generated stable UUIDs (never autoincrement) | `id TEXT PRIMARY KEY` = UUIDv7 or ULID generated in Rust before insert. See Don't Hand-Roll (use `uuid`/`ulid`). |
| DATA-03 | Soft deletes only (tombstones); no hard delete from synced tables | `status='deleted'` transition via op log; no `DELETE FROM`. Materialized view filters tombstones. |
| DATA-04 | All mutations → append-only idempotent `(actor, counter)` op log folded into materialized views | `op_log` table + LWW reducer. See §Op-Log Reducer schema sketch. |
| DATA-05 | GTD lists are views/queries over the unified store, not separate tables | SQL views (`v_inbox`, `v_next_actions`, …) over `items` materialized state. |
| DATA-06 | Memory beliefs carry provenance (timestamp + source signal) so they can be corrected | `provenance` columns (`source_signal`, `observed_at`, `supersedes`) on belief/journal schema. D-12. |
| DATA-07 | Documented retain/evaporate retention policy | Written design artifact `docs/retention-policy.md`. D-12. No sweep built. |
| CAP-03 | All captures land in a single append-only inbox; originals immutable | Capture writes one `create_item` op; original payload never re-written. |
| CAP-04 | Capture works fully offline, never blocks on model (verified model killed) | No model anywhere in Phase 0; verification test kills any sidecar. |
| CAP-05 | Capture via at least global hotkey + on-device voice frontend | D-04 ships all three; `tauri-plugin-global-shortcut` + whisper-rs. |
| TICK-01 | `defer_until` on any item | `defer_until` column on tickler-defer concern (D-08). |
| TICK-02 | Daily sweep resurfaces due deferred items into the inbox | Deterministic sweep, D-09 trigger; emits `resurface` op. |
| TICK-03 | Soft/reversible defers visibly distinct from hard calendar | D-08: distinct concerns/types, distinct views + rendering. |
| TICK-04 | Someday/Maybe items can be tickled back so nothing rots | Someday items carry an optional `defer_until`; same sweep resurfaces. |
| REFL-02 | Daily journal prompts gently, stores each entry as a re-readable artifact | D-10/D-11: rotating hand-authored prompts; journal entries are items, re-readable. |
</phase_requirements>

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Global hotkey registration | Frontend Server (Tauri Rust core) | — | OS-level shortcut owned by the Rust host via `tauri-plugin-global-shortcut`, not the WebView. |
| Quick-capture popup window | Frontend Server (Tauri window mgmt) | Browser/Client (React render) | Window lifecycle/always-on-top is a Rust/Tauri concern; the form inside is a dumb shadcn surface. |
| On-device voice → transcript | API/Backend (Rust harness) | — | STT runs in-process in Rust (whisper-rs); the WebView only streams mic audio in or triggers a Rust command. Keeps capture model-free of the *LLM* and on-device. |
| Inbox write (capture) | API/Backend (`harness/capture.rs`) | Database (op log) | All mutation flows through the op log; capture is deterministic Rust. |
| Op-log → materialized view fold | Database / Backend (`store/oplog.rs`) | — | The reducer is the store's core; lists are read-time views. |
| GTD list queries | Database (SQL views) | Browser (render) | Lists are queries over materialized state, never separate tables (DATA-05). |
| Tickler sweep | API/Backend (`harness/tickler.rs`) | — | Deterministic scheduled code in the Rust host; no UI logic. |
| Journal entry storage | API/Backend + Database | Browser (compose UI) | Entry is an item; prompt rotation is deterministic Rust; compose box is shadcn. |
| Retain/evaporate policy | (none — design artifact) | — | Phase 0 writes a doc; no runtime tier owns it yet. |

## Standard Stack

> The core stack is **locked by CLAUDE.md and CONTEXT.md** (the authoritative project sources). Versions below are **verified against crates.io on 2026-06-14**. Where the live registry is newer than the CLAUDE.md pin, both are shown; the planner should treat the CLAUDE.md pin as the floor and may adopt the newer line if a quick compatibility check passes (flagged inline).

### Core
| Library | Version (verified crates.io 2026-06-14) | Purpose | Why Standard |
|---------|------|---------|--------------|
| `tauri` | 2.11.2 (CLAUDE.md says 2.10; newer is fine) [VERIFIED: crates.io] | Desktop app framework, Rust core + WebView | Locked D-01. Sovereign/low-footprint; multiwindow + global-shortcut + sql plugins all on the 2.x line. |
| `sqlx` | 0.9.0 (CLAUDE.md pins 0.8) [VERIFIED: crates.io] | Async, compile-time-checked SQL against SQLite | Locked D-01. **See Pitfall: sqlx 0.9 vs tauri-plugin-sql compat** — pin deliberately. |
| `tauri-plugin-sql` | 2.4.0 [VERIFIED: crates.io] | SQLite access from the Tauri app (wraps sqlx) | Convenience path for the frontend; the harness uses `sqlx`/`rusqlite` directly. |
| `uuid` | 1.23.3 [VERIFIED: crates.io] (use v7 feature) | Client-generated stable IDs (DATA-02) | UUIDv7 = time-ordered, index-friendly, globally unique, generated client-side. |
| `serde` / `serde_json` | 1.x [CITED: CLAUDE.md] | (De)serialize item payloads, journal, policy artifacts | Open-format JSON payloads — inspectable/portable. |
| `tokio` | 1.52.3 [VERIFIED: crates.io] | Async runtime for the Rust harness | Required by sqlx/tauri; the sweep timer + capture run on it. |
| `sqlite-vec` (Rust crate, loadable ext) | 0.1.9 [VERIFIED: crates.io] | Vector column co-located in the SAME SQLite file (D-03) | Phase 0 loads/registers the extension and reserves the storage shape; **no search built**. |

### Supporting
| Library | Version (verified) | Purpose | When to Use |
|---------|------|---------|-------------|
| `tauri-plugin-global-shortcut` | 2.3.2 [VERIFIED: crates.io] | Register the OS-global capture hotkey (D-05) | The hotkey frontend. `GlobalShortcutExt` in Rust. |
| `tauri-plugin-positioner` | 2.3.2 [VERIFIED: crates.io] | Position the always-on-top popup (e.g. center/under-cursor) | Optional convenience for the D-05 popup placement. |
| `ulid` | 1.2.1 [VERIFIED: crates.io] | Alternative to UUIDv7 if lexicographic sort preferred | Pick UUIDv7 **or** ULID — both are client-generated, sortable, sync-safe. Choose one and standardize. |
| `chrono` | latest (verify at plan time) | Timestamps for provenance + `defer_until` + sweep date logic | Provenance `observed_at`, tickler due comparisons. Store as ISO-8601 TEXT or epoch INTEGER. |
| `thiserror` / `anyhow` | latest | Error handling in the harness | `thiserror` for store/library errors; `anyhow` at command boundaries. |
| `whisper-rs` | 0.16.0 [VERIFIED: crates.io existence] `[ASSUMED]` for *suitability* | On-device STT (voice capture, D-04/D-06) | Safe Rust bindings to whisper.cpp; runs GGML quantized models fully on-device. See Voice Capture section + Package Legitimacy. |
| `cpal` | 0.18.1 [VERIFIED: crates.io] | Cross-platform microphone audio capture (PCM) | Feed mic PCM to whisper-rs. RustAudio-maintained. |
| `hound` | latest (verify) | WAV encode/decode if buffering audio frames | Only if a WAV intermediate is needed before transcription. |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| `whisper-rs` | `whisper-cpp-plus-rs` | Adds real-time PCM streaming + VAD out of the box, but far newer/lower-adoption — higher slop/maintenance risk. whisper-rs is the established, higher-download binding. `[ASSUMED]` |
| `whisper-rs` | `transcribe-rs` / `rwhisper` | Higher-level convenience wrappers; less control, smaller ecosystems. |
| UUIDv7 | ULID | Both sortable + client-generated. UUIDv7 is now standard UUID; ULID is Crockford-base32 shorter strings. Pick one. |
| Direct `sqlx` in harness | `rusqlite` | `rusqlite` is simpler for loadable-extension (sqlite-vec) registration and synchronous store code. Viable; the project locked `sqlx` (D-01) so use sqlx as primary, rusqlite only if sqlite-vec ext-load is awkward via sqlx. **Flag for plan-time spike.** |
| `tauri-plugin-sql` (frontend DB) | All DB access via Rust commands only | Cleaner boundary (UI never touches SQL); ARCHITECTURE.md mandates "UI is dumb, all logic in Rust." **Recommend: harness owns all SQL; do not expose raw SQL to the WebView.** |

**Installation (Cargo, planner to finalize):**
```bash
cargo install create-tauri-app --locked
# scaffold: cargo create-tauri-app  → React + TypeScript template, then add shadcn/ui
# src-tauri/Cargo.toml dependencies (versions = floors verified 2026-06-14):
#   tauri = "2"
#   tauri-plugin-sql = { version = "2", features = ["sqlite"] }
#   tauri-plugin-global-shortcut = "2"
#   sqlx = { version = "0.8", features = ["sqlite", "runtime-tokio"] }   # see compat pitfall before bumping to 0.9
#   uuid = { version = "1", features = ["v7"] }
#   serde = { version = "1", features = ["derive"] }; serde_json = "1"
#   tokio = { version = "1", features = ["rt-multi-thread", "macros", "time"] }
#   chrono = "0.4"; thiserror = "2"; anyhow = "1"
#   whisper-rs = "0.16"      # voice — gate behind human-verify (see Package Legitimacy)
#   cpal = "0.18"            # mic capture
# sqlite-vec: load as a SQLite loadable extension (asg017/sqlite-vec); register at connection open. NO vec queries this phase.
```

## Package Legitimacy Audit

> slopcheck could not be installed in this session (sandbox denied the `pip install`). Per the graceful-degradation rule, **agent-discovered packages are marked `[ASSUMED]` and the planner MUST gate each behind a `checkpoint:human-verify` task before install.** Core stack packages are locked by CLAUDE.md (authoritative project source) and were existence/version-verified on crates.io.

| Package | Registry | Age / Activity | Source Repo | slopcheck | Disposition |
|---------|----------|----------------|-------------|-----------|-------------|
| `tauri` 2.11.2 | crates.io | ~6.5M recent dl, upd 2026-05 | github.com/tauri-apps/tauri | unavailable | Approved (CLAUDE.md-locked) |
| `sqlx` 0.9.0 | crates.io | ~28M recent dl | github.com/launchbadge/sqlx | unavailable | Approved (CLAUDE.md-locked) |
| `tauri-plugin-sql` 2.4.0 | crates.io | ~261K recent dl | github.com/tauri-apps/plugins-workspace | unavailable | Approved (CLAUDE.md-locked) |
| `tauri-plugin-global-shortcut` 2.3.2 | crates.io | ~932K recent dl | github.com/tauri-apps/plugins-workspace | unavailable | Approved |
| `tauri-plugin-positioner` 2.3.2 | crates.io | ~112K recent dl | github.com/tauri-apps/plugins-workspace | unavailable | Approved |
| `uuid` 1.23.3 | crates.io | ~135M recent dl | github.com/uuid-rs/uuid | unavailable | Approved |
| `ulid` 1.2.1 | crates.io | ~6.8M recent dl | github.com/dylanhart/ulid-rs | unavailable | Approved (alt to uuid) |
| `tokio` 1.52.3 | crates.io | ~170M recent dl | github.com/tokio-rs/tokio | unavailable | Approved |
| `sqlite-vec` 0.1.9 | crates.io | upd 2026-05, 84 versions | github.com/asg017/sqlite-vec | unavailable | Approved (D-03-locked; well-known author asg017) |
| `cpal` 0.18.1 | crates.io | upd 2026-06 | github.com/RustAudio/cpal | unavailable | Approved (RustAudio org) |
| `whisper-rs` 0.16.0 | crates.io | ~318K recent dl, upd 2026-03 | (tazz4843/whisper-rs) | unavailable | **Flagged — planner adds `checkpoint:human-verify` before install** `[ASSUMED]` |
| `whisper-cpp-plus-rs` | (GitHub, may not be on crates.io) | new/low adoption | github.com/operator-kit/whisper-cpp-plus-rs | unavailable | NOT recommended for default (newer alt) `[ASSUMED]` |

**Packages removed due to slopcheck [SLOP] verdict:** none (slopcheck unavailable).
**Packages flagged for human verification before install:** `whisper-rs` (agent-discovered STT choice — confirm the crate's source repo, recent maintenance, and that the GGML model download path is the official whisper.cpp Hugging Face repo). The core Tauri/sqlx/uuid/tokio stack is project-locked and low-risk.

## Architecture Patterns

### System Architecture Diagram

```
   [Global hotkey]      [Quick-text box]      [Voice button]
        │ (OS event)          │ (main window)      │ (mic stream)
        ▼                     │                    ▼
  Tauri Rust core             │           cpal mic PCM → whisper-rs (on-device STT)
  shows always-on-top         │                    │  raw transcript (no cleanup, D-06)
  popup window (D-05)         │                    │
        │                     │                    │
        └─────────────┬───────┴────────────────────┘
                      ▼
            harness/capture.rs   (deterministic, NO model/LLM, synchronous)
                      │  emits ONE op: create_item{kind:capture, payload:{text}}
                      ▼
            store/oplog.rs  →  append-only op_log (actor,counter,ts,target,change)
                      │  fold (LWW reducer)
                      ▼
            items (materialized view table)  ── status, kind, defer_until, payload JSON, provenance
                      │
        ┌─────────────┼───────────────────────────────────┐
        ▼             ▼                                     ▼
   SQL views    harness/tickler.rs (daily sweep, D-09)   journal entries
  v_inbox,      finds defer_until ≤ today on tickler      (items kind=journal,
  v_someday,    concern → emits resurface op (silent,     re-readable, D-10/11)
  v_calendar,   flagged 'resurfaced', D-07)
  v_journal           │
        │             ▼
        └──────► rendered by React + shadcn (dumb surfaces, read via Tauri commands)

  [sqlite-vec extension loaded into the same .db file — storage shape reserved, NO queries Phase 0 (D-03)]
```

### Recommended Project Structure (Phase 0 slice of ARCHITECTURE.md)
```
src-tauri/
├── store/
│   ├── item.rs            # Item model: shared fields + typed payloads (DATA-01)
│   ├── oplog.rs           # Append-only op log + LWW materialized-view reducer (DATA-04)
│   ├── views.rs           # GTD lists as SQL queries/views (DATA-05)
│   ├── ids.rs             # Client-generated UUIDv7/ULID (DATA-02)
│   ├── vec.rs             # sqlite-vec extension load + column shape ONLY (D-03, no search)
│   └── migrations/        # Load-bearing schema migrations
├── harness/
│   ├── capture.rs         # Inbox write path — NEVER calls a model (CAP-03/04)
│   ├── voice.rs           # cpal mic → whisper-rs → raw transcript (D-06)
│   ├── tickler.rs         # Deterministic daily sweep (D-07/08/09; TICK-01..04)
│   └── journal.rs         # Rotating prompts + entry storage (D-10/11; REFL-02)
├── commands.rs            # Tauri command surface for the UI (the only UI↔store seam)
└── lib.rs / main.rs       # App setup: window mgmt, popup, global-shortcut registration (D-05)
src/                       # React + shadcn — dumb surfaces only (D-02)
├── capture/               # Quick-text box + voice button + popup form
├── lists/                 # Inbox / Someday / Calendar views
└── journal/               # Journal compose + re-read view
docs/
└── retention-policy.md    # The written retain/evaporate policy artifact (DATA-07, D-12)
```
**Note (D-02 + global rule):** reuse existing shadcn components only — do not author new component primitives. Inbox list = shadcn list/card; capture box = shadcn input/textarea; journal = shadcn textarea + card; prompt nudge = shadcn dialog/alert (dismissible).

### Pattern 1: Unified "item with a type" (DATA-01)
**What:** One `items` materialized table with shared columns (`id`, `kind`, `status`, `created_at`, `source`, `project_id`, `defer_until`) + a `payload` JSON column for type-specific fields. `kind ∈ {task, note, project, reference, goal, fragment, journal, capture}`.
**When to use:** Every record. GTD lists are queries over this, never separate tables (DATA-05).
**Schema sketch:**
```sql
-- materialized view of current state (folded from op_log)
CREATE TABLE items (
  id          TEXT PRIMARY KEY,          -- client-generated UUIDv7/ULID (DATA-02)
  kind        TEXT NOT NULL,             -- task|note|project|reference|goal|fragment|journal|capture
  status      TEXT NOT NULL,             -- active|deferred|done|deleted  (tombstone via status, DATA-03)
  created_at  TEXT NOT NULL,             -- ISO-8601
  source      TEXT NOT NULL,             -- hotkey|quicktext|voice|sweep|journal  (provenance signal, DATA-06)
  project_id  TEXT,                      -- self-FK for leverage chain (later phases)
  payload     TEXT NOT NULL DEFAULT '{}',-- type-specific JSON
  -- provenance / versioning foundations (D-12, DATA-06):
  observed_at TEXT,                      -- when this fact/belief was observed
  source_signal TEXT,                    -- what produced it (override id, journal id, ...)
  supersedes  TEXT,                      -- id of the belief this one replaces (versioning)
  updated_actor TEXT NOT NULL,           -- last writer (LWW bookkeeping)
  updated_counter INTEGER NOT NULL       -- last (actor,counter) applied
);
```

### Pattern 2: Append-only op log + LWW materialized-view reducer (DATA-03, DATA-04 — THE phase-defining pattern)
**What:** No code ever does in-place `UPDATE`/`DELETE` on `items` directly. Every mutation is appended to `op_log` as a small idempotent op stamped `(actor, counter)`; a reducer folds ops into the `items` materialized view. Today the reducer is trivial last-writer-wins for a single actor; later, the same ops feed a CRDT engine (Loro) with **no schema rewrite** (Pattern 3, ARCHITECTURE.md; Anti-Pattern 3/4).
**When to use:** Every write, from day one. This is the single highest-leverage decision in the milestone (Pitfall 2, HIGH recovery cost).
**Schema sketch:**
```sql
CREATE TABLE op_log (
  op_id     TEXT PRIMARY KEY,            -- UUIDv7/ULID per op, globally unique + idempotent
  actor     TEXT NOT NULL,               -- this device/replica id (stable, client-generated)
  counter   INTEGER NOT NULL,            -- monotonic per-actor Lamport-ish counter
  ts        TEXT NOT NULL,               -- wall-clock ISO-8601 (tiebreak / audit)
  target    TEXT NOT NULL,               -- item id this op mutates
  change    TEXT NOT NULL,               -- JSON: {op:"create_item"|"set_field"|"set_status"|"resurface", ...}
  UNIQUE(actor, counter)                 -- idempotency: applying the same (actor,counter) twice is a no-op
);
```
```rust
// store/oplog.rs — single-actor LWW fold (Change is a small enum)
struct Op { op_id: Ulid, actor: ActorId, counter: u64, ts: DateTime<Utc>, target: ItemId, change: Change }
// apply(): INSERT op (ignore if (actor,counter) already present → idempotent);
//          then UPSERT items row, keeping the field whose (actor,counter) is highest (LWW).
// Soft delete = set_status("deleted"); NEVER `DELETE FROM items`.
// Later: feed the SAME ops into Loro for real concurrent merge (defer the engine, keep the envelope).
```
**Idempotency requirement:** every op must be safe to apply twice (the `UNIQUE(actor,counter)` + UPSERT-by-stamp gives this). This is what makes the two-replica merge test (Validation Architecture) converge.

### Pattern 3: GTD lists as views, not tables (DATA-05)
```sql
CREATE VIEW v_inbox AS
  SELECT * FROM items WHERE kind='capture' AND status='active' ORDER BY created_at;
CREATE VIEW v_someday AS
  SELECT * FROM items WHERE kind IN ('task','fragment') AND status='deferred';
-- resurfaced items reappear in inbox via a 'resurfaced' marker in payload (D-07)
CREATE VIEW v_journal AS
  SELECT * FROM items WHERE kind='journal' ORDER BY created_at DESC;
```

### Pattern 4: Tickler — soft defer vs hard calendar as DISTINCT concerns (D-08, TICK-01..04)
**What:** Do NOT model "one `defer_until` + soft/hard flag." Model two distinct concerns over the unified store:
- **Soft tickler defer** (reversible): an item with `defer_until` set + `kind` in the deferrable set; the sweep silently resurfaces it (D-07). Someday/Maybe items participate (TICK-04).
- **Hard calendar commitment**: a distinct item kind/payload shape representing a fixed time commitment; the sweep does **not** touch it; it renders in a distinct calendar view (TICK-03).
Both live in `items`; the *distinction is in kind/payload + which views render them*, satisfying "visibly distinct" without a separate table.
**Sweep (D-09):** runs (a) on first app-open per day (catch-up — covers a machine that was off) and (b) on a daily timer while open. Deterministic: `SELECT items WHERE defer_until ≤ today AND status='deferred' AND <soft-tickler concern>` → emit a `resurface` op flipping status to `active` and marking payload `resurfaced=true` (silent, D-07).

### Pattern 5: Voice capture stays model-free of the LLM, on-device, transcript-immutable (D-06)
**What:** Mic PCM (`cpal`) → on-device STT (`whisper-rs` + a small quantized GGML model) → the **raw transcript IS the inbox item**, written verbatim via one `create_item` op. No LLM, no cleanup, no audio blob stored. STT runs in-process in the Rust harness; the WebView only triggers a command / streams audio.
**Model recommendation `[ASSUMED]`:** ship a small quantized English GGML model (e.g. `ggml-base.en` q5_0, ~50-60MB) downloaded from the official whisper.cpp Hugging Face repo at first run or bundled; pick size at plan time per the accuracy/latency tradeoff. Confirm via the human-verify checkpoint.
**Why "model-free at capture" still holds:** the constraint is about the *LLM* (the model-of-user). STT is a deterministic transcription step, runs fully on-device, and produces the immutable original — it does not classify, parse, or enrich. CAP-04's "works with the model process killed" refers to the LLM harness (Phase 1); in Phase 0 there is no LLM process at all, so capture is trivially model-free.

### Anti-Patterns to Avoid (from ARCHITECTURE.md + PITFALLS.md)
- **Autoincrement / server-assigned IDs** on items → forces a sync rewrite. Use client UUIDv7/ULID (DATA-02).
- **`DELETE FROM` on item tables** → no tombstone to reconcile. Soft-delete via status only (DATA-03).
- **In-place row mutation as the write path** → no causal identity to merge. All writes go through the op log (DATA-04).
- **Adopting a full CRDT engine (Loro) now** → over-building deferred sync. Keep the envelope, defer the engine.
- **A single `defer_until` + soft/hard boolean** → violates D-08. Model distinct concerns.
- **Cleaning up / parsing the voice transcript at capture** → violates D-06/immutability. Store verbatim.
- **Authoring new shadcn component primitives** → violates D-02 + global rule. Reuse existing only.
- **Exposing raw SQL to the WebView** → violates "UI is dumb." All store access via Rust commands.
- **Embedding-soup memory** → out of scope here, but do not seed it; provenance is structured columns, not vectors.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Stable unique IDs | Custom random/timestamp ID scheme | `uuid` (v7) or `ulid` | Collision-safe, sortable, sync-ready; getting this wrong breaks DATA-02 forever. |
| Global OS hotkey | Manual platform key hooks | `tauri-plugin-global-shortcut` | Cross-platform, capability-gated, the Tauri-blessed path (D-05). |
| Always-on-top popup window | Custom window chrome | Tauri `WebviewWindow` + `set_always_on_top(true)` + `tauri-plugin-positioner` | Native window mgmt; see known bug #9439 (call after show+focus). |
| Microphone capture | Raw CoreAudio/WASAPI | `cpal` | RustAudio cross-platform PCM; feeds STT. |
| On-device STT | Hand-port Whisper | `whisper-rs` (whisper.cpp bindings) | Mature C++ kernel, GGML quantized, runs on-device. `[ASSUMED]` — gated. |
| SQL access / migrations | String-concat SQL | `sqlx` (compile-time-checked) + a migrations dir | Type-safe, prevents drift; D-01-locked. |
| Vector column shape | Custom blob format | `sqlite-vec` ext (shape only this phase) | Locks D-03 storage shape so Phase 2 search slots in. |
| Date/defer math | Manual epoch arithmetic | `chrono` | Timezone/DST-correct due comparisons for the deterministic sweep. |
| CRDT merge (LATER) | Hand-rolled merge engine | The op log → Loro fold when sync ships | Keep the envelope now; do NOT build merge this phase. |

**Key insight:** Phase 0's value is *discipline*, not features. The only thing you must build by hand is the **single-actor LWW reducer** (small, ~100 lines) — and even that is structured so a real CRDT library replaces it later without touching the schema.

## Runtime State Inventory

> Greenfield phase. No pre-existing runtime state to migrate. Listed for completeness because Phase 0 *creates* state shapes downstream phases inherit.

| Category | Items Found | Action Required |
|----------|-------------|------------------|
| Stored data | None — greenfield. Phase 0 creates the first `items`/`op_log`/journal tables. | Create migrations. |
| Live service config | None. No external services (no LLM, no relay) in Phase 0. | None. |
| OS-registered state | The **global hotkey** (D-05) is OS-registered at app launch via `tauri-plugin-global-shortcut`. | Register on app setup; unregister on exit; document the chosen chord. |
| Secrets/env vars | None. No secrets in Phase 0 (no model endpoint, no sync). | None. |
| Build artifacts | None pre-existing; the Tauri scaffold + `target/` will be generated. | Standard `.gitignore`. |

**Nothing found in stored-data/secrets/live-service categories — verified: repo contains only `.planning/`, `CLAUDE.md`, `telos-product-spec.md`, `.git/`.**

## Common Pitfalls

### Pitfall 1: A data model that *looks* CRDT-ready but blocks merge later (PITFALLS.md Pitfall 2 — HIGH recovery cost)
**What goes wrong:** Autoincrement IDs, hard deletes, in-place mutation, integer-position list ordering — each reasonable for one device, each forcing a migration-grade rewrite at first offline merge.
**Why it happens:** "Sync-ready" misread as "add a library later" instead of "schema obeys CRDT invariants now."
**How to avoid:** Client UUIDv7/ULID; tombstone-only deletes; all writes via the idempotent `(actor,counter)` op log; for any ordering use fractional-index keys, never contiguous integers. **Verify with the two-replica merge simulation (Validation Architecture).**
**Warning signs:** any `AUTOINCREMENT`/`SERIAL` PK on items; any `DELETE FROM items`; "we'll figure out merge when we add mobile."

### Pitfall 2: Capture that secretly depends on a process (CAP-04)
**What goes wrong:** Capture path touches something that can be down → "get it out of your head in one move" breaks intermittently.
**How to avoid:** Capture = one synchronous op-log write, zero network, zero model. In Phase 0 there's no LLM at all; keep it that way. **Verify by killing any sidecar process and capturing successfully.**
**Warning signs:** any await on a network/model handle in `capture.rs`; STT path that calls out.

### Pitfall 3: Opaque memory foundations missing provenance/versioning (PITFALLS.md Pitfall 3 — MEDIUM, but retrofit = memory migration)
**What goes wrong:** Adding provenance/versioning later is a memory migration. Beliefs with no source signal can't be corrected (violates DATA-06).
**How to avoid (D-12):** put `source_signal`, `observed_at`, `supersedes` columns in the schema **now**, even though no beliefs are written yet. Write `docs/retention-policy.md` now. Build no sweep, no belief-writing.
**Warning signs:** a journal/belief row with no traceable source; "we'll add timestamps when the dossier exists."

### Pitfall 4: sqlx 0.9 vs tauri-plugin-sql version skew
**What goes wrong:** CLAUDE.md pins `sqlx@0.8` + `tauri-plugin-sql@2.3.2`; crates.io now ships `sqlx@0.9.0` + `tauri-plugin-sql@2.4.0`. Mixing a 0.9 `sqlx` in the harness with a plugin built against 0.8 can produce two incompatible `sqlx` versions in the tree (type mismatches on `SqlitePool`).
**How to avoid:** Decide one `sqlx` line for the whole workspace. Safest: keep the CLAUDE.md `sqlx@0.8` floor and the matching `tauri-plugin-sql` it was tested against, OR have the harness own all DB access via a directly-managed connection (rusqlite/sqlx) and not share pools with the plugin. **Flag as a plan-time compatibility spike.**
**Warning signs:** `cargo tree | grep sqlx` shows two versions; trait-impl errors on query types.

### Pitfall 5: Tauri always-on-top not applying (GitHub #9439)
**What goes wrong:** `set_always_on_top(true)` called before the window is shown/focused silently no-ops on some platforms.
**How to avoid:** Show → `set_focus()` → then `set_always_on_top(true)` for the D-05 popup; verify on the target OS.

### Pitfall 6: Over-capture seeds a liability (PITFALLS.md Pitfall 6)
**What goes wrong:** "Log everything" instinct bakes a retain-everything default into the schema.
**How to avoid (D-07/D-12):** the written retain/evaporate policy defaults to retaining *less*; design forgetting as tombstone + retention (interacts with the CRDT discipline), not hard delete. Phase 0 documents the policy only.

## Code Examples

### Global shortcut → show always-on-top popup (Tauri 2, Rust) — D-05
```rust
// Source: v2.tauri.app/plugin/global-shortcut + github.com/tauri-apps/tauri#9439 (ordering fix)
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

tauri::Builder::default()
  .plugin(tauri_plugin_global_shortcut::Builder::new().build())
  .setup(|app| {
    let shortcut: Shortcut = "CmdOrCtrl+Shift+Space".parse()?;
    app.global_shortcut().on_shortcut(shortcut, |app, _sc, _ev| {
      if let Some(win) = app.get_webview_window("capture") {
        let _ = win.show();
        let _ = win.set_focus();
        let _ = win.set_always_on_top(true); // AFTER show+focus (issue #9439)
      }
    })?;
    Ok(())
  })
  // ...
```
[CITED: v2.tauri.app/plugin/global-shortcut; github.com/tauri-apps/tauri/issues/9439]

### Capture write = one idempotent op (no model, synchronous) — CAP-03/04
```rust
// harness/capture.rs — deterministic, no network/model
pub async fn capture_text(store: &Store, actor: &ActorId, text: String, source: &str) -> Result<ItemId> {
    let id = ids::new_item_id();          // client-generated UUIDv7/ULID (DATA-02)
    let op = Op::create_item(actor, store.next_counter(actor), id, Kind::Capture, json!({"text": text}), source);
    store.apply(op).await?;               // append to op_log + fold into items (DATA-04)
    Ok(id)                                // returns instantly; original immutable (CAP-03)
}
```

### sqlite-vec extension load (shape only — NO search this phase) — D-03
```rust
// store/vec.rs — register the loadable extension at connection open so the column shape is reserved.
// Do NOT run any vec0 virtual-table query in Phase 0; this just guarantees the storage shape
// (vectors live in the SAME .db file) so Phase 2 search is additive, not a migration.
// (sqlite-vec crate 0.1.9, asg017/sqlite-vec — load via the connection's extension API)
```
[VERIFIED: crates.io sqlite-vec 0.1.9]

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| `sqlx@0.8` | `sqlx@0.9.0` | 2026-05 | CLAUDE.md pin is now one minor behind; decide workspace line (Pitfall 4). |
| Tauri 2.10 | Tauri 2.11.2 | 2026-05 | Newer patch line; plugins (global-shortcut/sql/positioner) all on 2.x and current. |
| UUIDv4 | UUIDv7 (time-ordered) | UUIDv7 now standard | Index-friendly client IDs; preferred over v4 for DATA-02. |

**Deprecated/outdated:** Nothing in the locked stack is deprecated. `vosk` (alt STT) last updated 2024-10 — avoid; whisper.cpp ecosystem is the live path.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | `whisper-rs` 0.16.0 is the right on-device STT binding for D-04/D-06 | Standard Stack / Voice Capture | MEDIUM — agent-discovered. Mitigated by human-verify checkpoint; alternatives (whisper-cpp-plus-rs, transcribe-rs) exist. |
| A2 | `ggml-base.en` q5_0 (~50-60MB) is an appropriate STT model size/quality | Pattern 5 | LOW-MEDIUM — model size is a plan-time tunable; bigger model = better accuracy, more RAM/latency. |
| A3 | sqlite-vec loads cleanly via the chosen connection layer (sqlx vs rusqlite) | Pattern / Pitfall 4 | MEDIUM — loadable-extension support differs between sqlx and rusqlite; may need rusqlite for the connection that loads the ext. Plan-time spike. |
| A4 | Keeping `sqlx@0.8` (CLAUDE.md floor) avoids tauri-plugin-sql skew | Pitfall 4 | LOW — conservative choice; verify with `cargo tree`. |
| A5 | STT counts as "model-free at capture" because the constraint targets the LLM, not transcription | Pattern 5 | LOW — consistent with D-06 (transcript IS the capture) and CONTEXT.md; confirm interpretation with user if doubted. |

## Open Questions

1. **sqlx vs rusqlite for the sqlite-vec-loading connection**
   - What we know: sqlite-vec is a loadable C extension; the harness needs to register it at connection open. CLAUDE.md locks `sqlx`.
   - What's unclear: whether `sqlx`'s SQLite connection exposes extension-loading as ergonomically as `rusqlite`.
   - Recommendation: short plan-time spike. If sqlx ext-load is awkward, use `rusqlite` for the store connection and keep `sqlx` only where compile-time checks add value — or use rusqlite throughout the harness store layer.

2. **sqlx 0.8 vs 0.9 workspace line** (Pitfall 4)
   - Recommendation: default to the CLAUDE.md `sqlx@0.8` floor + matching `tauri-plugin-sql`; the harness owns all DB access so the plugin's SQL surface need not be exposed to the WebView at all (cleaner per ARCHITECTURE.md).

3. **STT model size + bundling vs first-run download**
   - Recommendation: bundle a small `base.en` quantized GGML for zero-config first run; allow a larger model as an opt-in. Gate the crate choice via human-verify.

4. **Whether to expose the popup as a separate Tauri window or an overlay on the main window**
   - Recommendation: separate `WebviewWindow` labeled `capture`, decorations off, always-on-top, summoned by the hotkey (D-05) — independent of main-window focus.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust toolchain (cargo/rustc) | Entire backend build | ✓ | cargo 1.89.0 / rustc 1.89.0 | — (meets Loro 1.83+ / plugin 1.80+ floors) |
| Node.js | Frontend (React + shadcn build) | ✓ | v22.18.0 | — |
| npm | Frontend deps | ✓ | 10.9.3 | — |
| `cargo-tauri` CLI | scaffold/dev/build | ✗ (not checked-installed) | — | `cargo install create-tauri-app --locked` then `cargo tauri` |
| C/C++ toolchain (for whisper.cpp build via whisper-rs) | Voice capture | likely (Xcode CLT on macOS) | — | Verify `cc`/clang present; whisper-rs builds whisper.cpp from source |
| Microphone access | Voice capture (D-04) | runtime (macOS mic permission) | — | macOS will prompt; add `NSMicrophoneUsageDescription`; voice degrades to text-only if denied |
| GGML STT model file | Voice transcription | ✗ (not yet fetched) | — | Download `ggml-base.en` from official whisper.cpp HF repo, or bundle |

**Missing dependencies with no fallback:** none blocking. All gaps have install/fetch paths.
**Missing dependencies with fallback:** `cargo-tauri` (install), STT model (download/bundle), mic permission (degrade to text capture if denied — the other two CAP-05 frontends still satisfy "at least a global hotkey").

## Validation Architecture

> nyquist_validation = true (config) → section included.

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in `#[test]` + `cargo test` for the harness/store; (frontend tests minimal this phase) |
| Config file | none yet — Wave 0 creates `src-tauri/Cargo.toml` test deps |
| Quick run command | `cargo test -p kairostime-tauri <module>` (per-module, fast) |
| Full suite command | `cargo test` (workspace) |

### Phase Requirements → Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| DATA-02 | IDs are client-generated, unique, sortable | unit | `cargo test store::ids` | ❌ Wave 0 |
| DATA-03 | Delete is a status tombstone; row never removed; absent from inbox view | unit | `cargo test store::tombstone` | ❌ Wave 0 |
| DATA-04 | Applying same `(actor,counter)` op twice is a no-op (idempotency) | unit | `cargo test store::oplog_idempotent` | ❌ Wave 0 |
| DATA-04 | **Two-replica merge converges:** two op streams folded in either order yield identical `items` state | unit | `cargo test store::two_replica_merge_converges` | ❌ Wave 0 |
| DATA-05 | GTD lists are views; a captured item appears in `v_inbox`, never in a separate table | unit | `cargo test store::views` | ❌ Wave 0 |
| CAP-03 | Original capture payload never mutated after creation | unit | `cargo test capture::original_immutable` | ❌ Wave 0 |
| CAP-04 | **Capture succeeds with no model/sidecar process running** (kill-the-process test) | integration | `cargo test capture::offline_with_process_killed` | ❌ Wave 0 |
| CAP-05 | Voice transcript lands verbatim as inbox item (D-06) | integration | `cargo test voice::transcript_verbatim` (mocked STT) | ❌ Wave 0 |
| TICK-01/02 | `defer_until` set; sweep resurfaces due items (deterministic on a fixed clock) | unit | `cargo test tickler::sweep_resurfaces_due` | ❌ Wave 0 |
| TICK-02 | Sweep is deterministic: same inputs + clock → same resurfaced set | unit | `cargo test tickler::sweep_deterministic` | ❌ Wave 0 |
| TICK-03 | Soft tickler defer and hard calendar item land in distinct views | unit | `cargo test tickler::soft_vs_hard_distinct` | ❌ Wave 0 |
| TICK-04 | Someday/Maybe item with `defer_until` is tickled back | unit | `cargo test tickler::someday_tickled_back` | ❌ Wave 0 |
| DATA-06 | Journal/belief rows carry provenance (source_signal + observed_at) | unit | `cargo test store::provenance_present` | ❌ Wave 0 |
| REFL-02 | Journal stores a re-readable entry; prompt rotation is deterministic | unit | `cargo test journal::entry_rereadable` / `journal::prompt_rotation_deterministic` | ❌ Wave 0 |
| DATA-07 | Retain/evaporate policy artifact exists | doc-check | assert `docs/retention-policy.md` exists & non-empty (CI grep) | ❌ Wave 0 |

### Sampling Rate
- **Per task commit:** `cargo test -p kairostime-tauri <touched module>`
- **Per wave merge:** `cargo test` (full workspace) + `cargo clippy -- -D warnings`
- **Phase gate:** full suite green + the four "Looks Done But Isn't" checks below pass, before `/gsd-verify-work`.

### Phase-gate manual/scripted checks (from PITFALLS.md "Looks Done But Isn't")
- [ ] CRDT-ready: no `AUTOINCREMENT` on items, no `DELETE FROM items`, no integer-position ordering — `grep` audit + the two-replica merge test passes.
- [ ] Offline-always: capture works with any sidecar/model process killed (CAP-04 test runs with nothing else running).
- [ ] Provenance: every journal entry has a source + timestamp (DATA-06 test).
- [ ] Retention: `docs/retention-policy.md` answers "what's retained and can I delete it"; no audio blob stored for voice (D-06).

### Wave 0 Gaps
- [ ] `src-tauri/Cargo.toml` with `[dev-dependencies]` (test clock/mock helpers) — framework setup
- [ ] `store/tests/` (or `#[cfg(test)]` modules): ids, oplog idempotency, two-replica merge, tombstone, views, provenance
- [ ] `harness/tests/`: capture immutability + offline-with-process-killed, tickler determinism + soft/hard distinction, voice transcript-verbatim (mock STT so no model is needed)
- [ ] A fixed/injectable clock abstraction so the tickler sweep and `defer_until` tests are deterministic
- [ ] CI doc-existence check for `docs/retention-policy.md`

*No existing test infrastructure (greenfield) — all of the above are net-new Wave 0 work.*

## Security Domain

> security_enforcement = true, ASVS level 1 (config). Phase 0 is a local desktop app with no network, no auth, no remote model — most categories N/A, but local-data and input categories apply.

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | Single-user local app; no auth surface in Phase 0. |
| V3 Session Management | no | No sessions. |
| V4 Access Control | partial | Tauri **capability/permission scoping**: grant the WebView only the commands/plugins it needs (global-shortcut, the capture/list/journal commands). Do not expose raw SQL/filesystem. |
| V5 Input Validation | yes | Validate/clamp capture text + journal length; treat transcript as untrusted text; parameterized SQL only (sqlx) — no string-concat queries. |
| V6 Cryptography | deferred | At-rest encryption of the local DB/journal is noted in PITFALLS.md (most sensitive artifact). Phase 0 may defer encryption but should not block adding it; do not write the model-of-user to disk in a way that precludes later encryption. Flag for the user. |
| V7 Error Handling/Logging | yes | Do not log full capture/journal contents at info level (privacy); errors via `thiserror`/`anyhow` without leaking personal text. |

### Known Threat Patterns for Rust + Tauri + SQLite (local-first)
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| SQL injection via capture/journal text | Tampering | Parameterized queries only (sqlx compile-time-checked); never format SQL with user text. |
| Over-broad WebView capabilities | Elevation of Privilege | Tauri capability files scoped to the minimum commands; UI never gets raw SQL/FS access. |
| Plaintext personal data at rest | Information Disclosure | Note for user: plan at-rest encryption of the DB (the model-of-you constraint). Phase 0 design must not preclude it. |
| Loadable-extension (sqlite-vec) supply chain | Tampering | Pin the sqlite-vec extension to a verified build from asg017/sqlite-vec; load only that file. |
| Microphone capture beyond consent | Information Disclosure | Request mic permission explicitly (`NSMicrophoneUsageDescription`); capture only while voice-capture is active; discard audio after transcription (D-06 — no blob stored). |

## Sources

### Primary (HIGH confidence)
- `CLAUDE.md` (project) — locked Technology Stack table, version-compatibility notes, What-NOT-to-Use, shadcn rule — design intent of record.
- `.planning/research/ARCHITECTURE.md` — Pattern 3 (merge-envelope), Pattern 4 (inspectable memory), `src-tauri/` structure, build order.
- `.planning/research/PITFALLS.md` — Pitfall 2/3/6, "Looks Done But Isn't" checklist, recovery costs.
- `.planning/phases/00-deterministic-foundation/00-CONTEXT.md` — D-01..D-12 + Claude's-Discretion + deferred.
- crates.io API (verified 2026-06-14): `tauri` 2.11.2, `sqlx` 0.9.0, `tauri-plugin-sql` 2.4.0, `tauri-plugin-global-shortcut` 2.3.2, `tauri-plugin-positioner` 2.3.2, `uuid` 1.23.3, `ulid` 1.2.1, `tokio` 1.52.3, `sqlite-vec` 0.1.9, `cpal` 0.18.1, `whisper-rs` 0.16.0 (existence + version).

### Secondary (MEDIUM confidence)
- [Tauri v2 Global Shortcut plugin](https://v2.tauri.app/plugin/global-shortcut/) + [issue #9439 always-on-top ordering](https://github.com/tauri-apps/tauri/issues/9439) — popup pattern.
- [whisper.cpp (ggml-org)](https://github.com/ggml-org/whisper.cpp) + [whisper-rs ecosystem search] — STT engine/model selection (agent-discovered → `[ASSUMED]`).
- [asg017/sqlite-vec](https://github.com/asg017/sqlite-vec) — co-located vector storage shape.

### Tertiary (LOW confidence)
- WebSearch on whisper-cpp-plus-rs / transcribe-rs / rwhisper alternatives — not recommended as default; listed for completeness.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — CLAUDE.md-locked + crates.io-verified versions; only STT engine is MEDIUM (gated).
- Architecture / op-log envelope: HIGH — directly from ARCHITECTURE.md Pattern 3, the canonical local-first recipe.
- Pitfalls: HIGH — sourced from PITFALLS.md (well-cited) + a verified version-skew (sqlx 0.8/0.9) discovered this session.
- Voice/STT: MEDIUM — agent-discovered crate; flagged `[ASSUMED]`, human-verify checkpoint required.

**Research date:** 2026-06-14
**Valid until:** 2026-07-14 (stable stack; re-check sqlx/tauri-plugin-sql compat and STT crate before adopting newer lines)
