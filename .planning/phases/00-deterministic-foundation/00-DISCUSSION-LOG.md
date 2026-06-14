# Phase 0: Deterministic Foundation - Discussion Log

> **Audit trail only.** Do not use as input to planning, research, or execution agents.
> Decisions are captured in CONTEXT.md — this log preserves the alternatives considered.

**Date:** 2026-06-14
**Phase:** 0-Deterministic Foundation
**Areas discussed:** Stack lock, Capture frontends, Tickler resurfacing UX, Journal & substrate seed

---

## Stack lock

### Backend stack
| Option | Description | Selected |
|--------|-------------|----------|
| Lock it (recommended) | Adopt Rust + Tauri 2 + SQLite as the foundation now | ✓ |
| Lock backend, revisit frontend later | Commit backend, keep frontend open | |
| Revisit the whole stack | Reconsider language/framework before writing anything | |

**User's choice:** Lock it.

### Frontend framework
| Option | Description | Selected |
|--------|-------------|----------|
| React + shadcn/ui (recommended) | Largest shadcn ecosystem to reuse from | ✓ |
| Svelte + shadcn-svelte | Smaller bundles, smaller ecosystem | |
| You decide | — | |

**User's choice:** React + shadcn/ui.

### Day-one vector store
| Option | Description | Selected |
|--------|-------------|----------|
| sqlite-vec, one file (recommended) | Vectors inside the same SQLite file | ✓ |
| LanceDB alongside | Separate embedded vector store | |
| Defer — spike during planning | Resolve with the planned 30-min spike | |

**User's choice:** sqlite-vec, one file.
**Notes:** Resolves the STATE.md Phase-0 vector-store spike in favor of sqlite-vec. No semantic search in Phase 0 (Phase 2) — this only locks the storage shape.

---

## Capture frontends

### What ships in Phase 0
| Option | Description | Selected |
|--------|-------------|----------|
| Hotkey + text first, voice fast-follow | Defer voice to a follow-up plan | |
| Hotkey + text + voice all in Phase 0 | Bundle on-device Whisper-class STT now | ✓ |
| You decide | — | |

**User's choice:** All three in Phase 0.

### Hotkey behavior
| Option | Description | Selected |
|--------|-------------|----------|
| Lightweight quick-capture popup (recommended) | Always-on-top input that takes the thought and vanishes | ✓ |
| Focus main app capture box | Bring full app forward | |
| You decide | — | |

**User's choice:** Lightweight quick-capture popup.

### Voice transcript immutability
| Option | Description | Selected |
|--------|-------------|----------|
| Raw transcript IS the immutable capture (recommended) | STT output lands verbatim, no model cleanup | ✓ |
| Store audio + transcript both | Keep the audio blob too | |
| You decide | — | |

**User's choice:** Raw transcript is the immutable capture.

---

## Tickler resurfacing UX

### How due items reappear
| Option | Description | Selected |
|--------|-------------|----------|
| Silent insert into inbox, marked 'resurfaced' (recommended) | No interruption; visible next inbox visit | ✓ |
| Insert + a notification/badge | Also nudge with badge/notification | |
| You decide | — | |

**User's choice:** Silent insert, marked 'resurfaced'.

### Soft tickler vs hard calendar
| Option | Description | Selected |
|--------|-------------|----------|
| One defer_until field + a soft/hard flag (recommended) | Single mechanism, flag distinguishes | |
| Separate tickler vs calendar treatment | Distinctly-typed concerns from the start | ✓ |
| You decide | — | |

**User's choice:** Separate tickler vs calendar treatment.

### Sweep timing
| Option | Description | Selected |
|--------|-------------|----------|
| On first app open each day + a daily timer (recommended) | Catch-up + scheduled tick | ✓ |
| Scheduled timer only | Fire at a set local time | |
| You decide | — | |

**User's choice:** First app-open each day + daily timer.

---

## Journal & substrate seed

### Journal prompt
| Option | Description | Selected |
|--------|-------------|----------|
| Small fixed/rotating prompt set (recommended) | Hand-authored gentle prompts, model-free | ✓ |
| Free-write, no prompt | Open box, no prompt | |
| You decide | — | |

**User's choice:** Small fixed/rotating prompt set.

### Cadence
| Option | Description | Selected |
|--------|-------------|----------|
| Evening reflection, dismissible (recommended) | Once-a-day evening invite | |
| Morning | Invite in the morning | |
| Always-available, no scheduled invite | Always there, no prompt | |
| You decide | — | |

**User's choice:** Always available, **plus** one gentle prompt once a day (time-of-day left to Claude).

### Substrate depth (provenance / retention / dossier)
| Option | Description | Selected |
|--------|-------------|----------|
| Schema + documented policy only (recommended) | Provenance/versioning/values-vs-behavior in schema; retention policy documented; no machinery | ✓ |
| Schema + a minimal working retention sweep | Also build a deterministic retention/evaporation pass now | |
| You decide | — | |

**User's choice:** Schema + documented policy only.
**Notes:** User initially didn't understand the question; clarified that Phase 0 has no model so nothing writes beliefs yet, and the real decision is how much expensive-to-retrofit schema to lay now. User also asked for the intended Phase 5 dossier approach (structured multi-layer artifacts, provenance + versioning, stated-values-vs-observed-behavior separation, synthesis outside the daily loop, never embedding soup) and agreed with it — confirming the Phase 0 foundations to lay.

---

## Claude's Discretion

- On-device STT model/engine for voice (e.g. whisper.cpp + small quantized model).
- Item-type payload shapes and op-log reducer internals (LWW, single actor).
- Time-of-day for the once-daily journal prompt.
- Concrete schema layout for provenance, versioning, and values-vs-behavior split.

## Deferred Ideas

- Storing source audio alongside voice transcripts (considered, not chosen).
- Active retention/evaporation sweep (policy documented now; enforcement later, Phase 4/5).
- Notification/OS-badge nudge on tickler resurface (silent insert chosen for Phase 0).
- Full dossier/companion memory layer (Phase 5).
- Multi-device sync + real CRDT engine / Loro (deferred milestone; keep envelope only).
