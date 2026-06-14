---
phase: 0
slug: deterministic-foundation
status: draft
nyquist_compliant: false
wave_0_complete: false
created: 2026-06-14
---

# Phase 0 — Validation Strategy

> Per-phase validation contract for feedback sampling during execution.
> Seeded from `00-RESEARCH.md` §"Validation Architecture".

---

## Test Infrastructure

| Property | Value |
|----------|-------|
| **Framework** | Rust built-in `#[test]` + `cargo test` for the harness/store (frontend tests minimal this phase) |
| **Config file** | none yet — Wave 0 creates `src-tauri/Cargo.toml` with `[dev-dependencies]` |
| **Quick run command** | `cargo test -p kairostime-tauri <module>` (per-module, fast) |
| **Full suite command** | `cargo test` (workspace) + `cargo clippy -- -D warnings` |
| **Estimated runtime** | ~30s workspace (greenfield; grows with corpus) |

---

## Sampling Rate

- **After every task commit:** Run `cargo test -p kairostime-tauri <touched module>`
- **After every plan wave:** Run `cargo test` (full workspace) + `cargo clippy -- -D warnings`
- **Before `/gsd-verify-work`:** Full suite green AND the four "Looks Done But Isn't" phase-gate checks pass
- **Max feedback latency:** < 30 seconds

---

## Per-Task Verification Map

> Wave/Plan/Task IDs are assigned by the planner; this map fixes the requirement → automated-command contract the plans must honor.

| Requirement | Behavior | Test Type | Automated Command | File Exists |
|-------------|----------|-----------|-------------------|-------------|
| DATA-02 | IDs are client-generated, unique, sortable (UUIDv7/ULID) | unit | `cargo test store::ids` | ❌ W0 |
| DATA-03 | Delete is a status tombstone; row never removed; absent from inbox view | unit | `cargo test store::tombstone` | ❌ W0 |
| DATA-04 | Applying same `(actor,counter)` op twice is a no-op (idempotency) | unit | `cargo test store::oplog_idempotent` | ❌ W0 |
| DATA-04 | Two-replica merge converges: op streams folded in either order yield identical `items` state | unit | `cargo test store::two_replica_merge_converges` | ❌ W0 |
| DATA-05 | GTD lists are views; a captured item appears in `v_inbox`, never a separate table | unit | `cargo test store::views` | ❌ W0 |
| DATA-06 | Journal/belief rows carry provenance (`source_signal` + `observed_at`) | unit | `cargo test store::provenance_present` | ❌ W0 |
| DATA-07 | Retain/evaporate policy artifact exists & non-empty | doc-check | assert `docs/retention-policy.md` exists & non-empty | ❌ W0 |
| CAP-03 | Original capture payload never mutated after creation | unit | `cargo test capture::original_immutable` | ❌ W0 |
| CAP-04 | Capture succeeds with no model/sidecar process running (kill-the-process) | integration | `cargo test capture::offline_with_process_killed` | ❌ W0 |
| CAP-05 | Voice transcript lands verbatim as inbox item (D-06) | integration | `cargo test voice::transcript_verbatim` (mocked STT) | ❌ W0 |
| TICK-01/02 | `defer_until` set; sweep resurfaces due items (deterministic on fixed clock) | unit | `cargo test tickler::sweep_resurfaces_due` | ❌ W0 |
| TICK-02 | Sweep is deterministic: same inputs + clock → same resurfaced set | unit | `cargo test tickler::sweep_deterministic` | ❌ W0 |
| TICK-03 | Soft tickler defer and hard calendar item land in distinct views | unit | `cargo test tickler::soft_vs_hard_distinct` | ❌ W0 |
| TICK-04 | Someday/Maybe item with `defer_until` is tickled back | unit | `cargo test tickler::someday_tickled_back` | ❌ W0 |
| REFL-02 | Journal stores a re-readable entry; prompt rotation is deterministic | unit | `cargo test journal::entry_rereadable` / `journal::prompt_rotation_deterministic` | ❌ W0 |

*Status legend: ⬜ pending · ✅ green · ❌ red · ⚠️ flaky · W0 = created in Wave 0*

---

## Wave 0 Requirements

- [ ] `src-tauri/Cargo.toml` with `[dev-dependencies]` (test clock/mock helpers) — framework setup
- [ ] `store/` `#[cfg(test)]` modules: ids, oplog idempotency, two-replica merge, tombstone, views, provenance
- [ ] `harness/` tests: capture immutability + offline-with-process-killed, tickler determinism + soft/hard distinction, voice transcript-verbatim (mock STT so no model is needed)
- [ ] A fixed/injectable clock abstraction so the tickler sweep and `defer_until` tests are deterministic
- [ ] CI doc-existence check for `docs/retention-policy.md`

*No existing test infrastructure (greenfield) — all of the above are net-new Wave 0 work.*

---

## Phase-Gate "Looks Done But Isn't" Checks (from PITFALLS.md)

- [ ] **CRDT-ready:** no `AUTOINCREMENT` on items, no `DELETE FROM items`, no integer-position ordering — `grep` audit + the two-replica merge test passes.
- [ ] **Offline-always:** capture works with any sidecar/model process killed (CAP-04 test runs with nothing else running).
- [ ] **Provenance:** every journal entry has a source + timestamp (DATA-06 test).
- [ ] **Retention:** `docs/retention-policy.md` answers "what's retained and can I delete it"; no audio blob stored for voice (D-06).

---

## Manual-Only Verifications

| Behavior | Requirement | Why Manual | Test Instructions |
|----------|-------------|------------|-------------------|
| Global hotkey summons always-on-top quick-capture popup that vanishes after capture | CAP-05 / D-05 | OS-level global shortcut + window focus behavior not reliably automatable headless | Launch app; with another app focused, press the hotkey; type a thought; confirm popup vanishes and item is in `v_inbox` |
| Real on-device voice capture (live mic → STT → verbatim inbox item) | CAP-05 / D-06 | Live mic + real STT model; automated test uses mocked STT | Speak a phrase; confirm raw transcript landed verbatim, no model cleanup, no audio blob stored |
| `whisper-rs` / chosen STT crate legitimacy + build | CAP-05 | Slopcheck install was sandbox-denied; crate is `[ASSUMED]` — must be human-verified before relying on it | `checkpoint:human-verify` — confirm crate builds and produces a transcript on target hardware |

---

## Validation Sign-Off

- [ ] All tasks have an automated verify command or a Wave 0 dependency
- [ ] Sampling continuity: no 3 consecutive tasks without automated verify
- [ ] Wave 0 covers all ❌ (MISSING) references above
- [ ] No watch-mode flags in commands
- [ ] Feedback latency < 30s
- [ ] `nyquist_compliant: true` set in frontmatter (after planner wires every requirement to a task)

**Approval:** pending
