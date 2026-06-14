# Retention Policy

> Status: **design artifact** (DATA-07, D-12). Phase 0 **documents** this policy
> only — it builds **no enforcement sweep**. Active retention/evaporation is a
> later milestone (see "What this phase does NOT do"). This file exists so the
> retain-vs-evaporate stance is decided and inspectable *before* the corpus grows.

## The one question this answers

**What's retained, and can I delete it?**

Short answer: Kairostime retains **less by default**, keeps everything it does
retain as a plain, re-readable artifact you own, and lets you delete anything —
deletion is a reversible tombstone, never a hidden purge. Nothing personal ever
leaves your device in readable form.

## Philosophy: curated absorption over total capture

Kairostime is a sovereign daily companion, not a surveillance log. Over-capture
seeds a liability (RESEARCH Pitfall 6, anti-pattern: *panopticon cost*): the more
raw signal we hoard, the more there is to leak, to misread, and to feel watched
by. So the default is **curated absorption, not total capture** (D-07):

- **Retain what you deliberately wrote or said** — captures, journal entries,
  stated values. These are the corpus.
- **Evaporate the incidental** — transient byproducts of producing those
  artifacts (e.g. raw audio buffers, ephemeral UI state) are dropped once their
  artifact exists.
- **When unsure, retain less.** Storage is cheap; trust is not.

## What is retained vs evaporated, per item kind

| Item kind | Retained | Evaporated | Notes |
|-----------|----------|------------|-------|
| **Captures** (typed/voice thoughts) | The verbatim text, immutable, with provenance (`source_signal`, `observed_at`). | — | Original captures are append-only and never rewritten (CAP-03). |
| **Voice transcripts** | The **transcript text only** — it *is* the immutable inbox item, written verbatim (D-06). | The **raw audio blob is NOT stored.** The audio buffer is dropped immediately after on-device transcription. | No audio ever persists to disk or leaves the device. |
| **Journal entries** | The verbatim entry text, with provenance + versioning lineage (`supersedes`). The journal is the corpus; it is meant to last. | — | Re-readable plain artifacts (REFL-02); corrections supersede rather than erase. |
| **Stated values** (`kind='value'`) | What you explicitly say matters, kept distinct from observed behavior (D-12). | — | Foundation for a later, correctable model-of-you. |
| **Derived beliefs / dossier** | (Later phase) Structured, inspectable, correctable artifacts — never opaque embedding soup. | (Later phase) Stale/superseded beliefs evaporate under the retention sweep. | **No belief is written this phase**; this row documents the intended stance for the schema we are laying now. |
| **Op log** | The append-only history that materializes current state (DATA-03/04). | — | Retained to keep the merge-ready/CRDT envelope sound; it is local and never transmitted in readable form. |

## How forgetting works: tombstone + retention, not hard delete

Deletion is a **tombstone**, never a destructive `DELETE FROM` (DATA-03,
consistent with the CRDT envelope, DATA-03/sync-readiness):

1. **You can delete anything.** Deleting an item flips its status to `deleted`
   through the op log. It disappears from every view immediately.
2. **It is reversible and traceable.** Because deletion is an op, the act is
   recorded and auditable, and the item can be restored — important for a
   trustworthy thinking partner and required so multi-device sync converges later
   without resurrecting or losing rows.
3. **Evaporation (later phase) = scheduled tombstoning**, not silent shredding.
   When the retention sweep ships, "forgetting" means writing tombstone ops under
   a documented policy you can see and adjust — not an opaque background purge.
4. **Hard erase remains possible and user-driven.** Because everything is a
   single inspectable SQLite file you own, a true hard delete / export / wipe is
   always available to you directly; the app never hides data from its owner.

## Privacy posture (at rest)

- The model-of-user and personal data **never leave the device in readable form**.
- At-rest database encryption is **deferred** this milestone; the schema/storage
  design must not preclude it (it does not — provenance/versioning live in plain
  columns that an encrypted store can carry unchanged). This is **flagged to the
  user**: until at-rest encryption ships, the local DB file is unencrypted on disk.
- Journal contents are the most sensitive artifact; full entry text is never
  logged at info level.

## What this phase does NOT do

- **No retention/evaporation sweep is implemented.** There is no `prune`,
  `forget`, or `evaporate` job. This document is the *policy*; enforcement is a
  later milestone (Deferred Ideas).
- **No belief-writing / dossier machinery.** The schema makes stated-values vs
  observed-behavior *expressible* (D-12); nothing computes or reconciles them yet.
- **No model.** Retention decisions described here are deterministic policy, not
  model-driven.
