---
phase: 00-deterministic-foundation
plan: 02
subsystem: capture-frontends
tags: [rust, tauri2, global-shortcut, always-on-top, voice, stt, whisper-rs, cpal, op-log, react, shadcn, model-free, immutable]

# Dependency graph
requires:
  - "00-01 — model-free op-log capture path (harness::capture::capture_text), Store, AppState, command seam, shadcn QuickCapture/Inbox"
  - "00-03 — additive shared-file edits to lib.rs / harness/mod.rs / commands/mod.rs (tickler module + command registrations, preserved)"
provides:
  - "Global-hotkey (CmdOrCtrl+Shift+Space) always-on-top quick-capture popup window (D-05) summoned even when the main app is unfocused"
  - "Dedicated `capture` WebviewWindow (decorations off, hidden-at-launch, always-on-top, skip-taskbar) + scoped capabilities/capture.json (V4 / T-00-08)"
  - "Transcriber trait abstraction: MockTranscriber (test) + feature-gated WhisperTranscriber (cpal mic + whisper-rs on-device STT)"
  - "Model-free voice capture path (harness::voice::capture_voice) writing the RAW transcript verbatim via the shared capture_text(source='voice') (D-04/D-06)"
  - "Audio buffer borrowed-and-discarded — no audio blob ever persisted (D-06 / T-00-06)"
  - "commands::voice::capture_voice Tauri command + shadcn VoiceButton.tsx trigger"
  - "Frontend window-routing: ?window=capture renders CapturePopup; main window renders App"
affects: [00-04-journal, all-downstream-phases]

# Tech tracking
tech-stack:
  added: [tauri-plugin-global-shortcut 2.3.2, "whisper-rs 0.16 (optional, feature=whisper)", "cpal 0.15 (optional, feature=whisper)"]
  patterns:
    - "global-shortcut summons a dedicated always-on-top popup window from Rust setup; ordering show() -> set_focus() -> set_always_on_top(true) (tauri#9439 / RESEARCH Pitfall 5)"
    - "voice STT runs in-process behind a Transcriber trait; the WebView only triggers a command and never sees raw audio (RESEARCH Pattern 5)"
    - "raw STT transcript IS the immutable inbox item — written verbatim via the shared model-free capture_text; NO cleanup/trim/casing/enrichment at capture (D-06)"
    - "audio captured transiently, transcribed, then dropped — never written to DB/FS (D-06 / T-00-06)"
    - "unverifiable network dependency (whisper-rs, package-legitimacy gate) isolated behind a cargo feature so the default build + entire test suite stay model-free and download nothing"
    - "one frontend bundle, multiple windows: ?window= query param selects the surface (capture popup vs full app)"

key-files:
  created:
    - "src-tauri/capabilities/capture.json — scoped capability for the popup window (core:default + global-shortcut:default only; no SQL/FS)"
    - "src-tauri/src/harness/voice.rs — Transcriber trait, MockTranscriber, feature-gated WhisperTranscriber + cpal recording, capture_voice path, voice::transcript_verbatim test"
    - "src-tauri/src/commands/voice.rs — capture_voice Tauri command (feature-aware)"
    - "src/capture/CapturePopup.tsx — shadcn always-on-top quick-capture popup surface (source='hotkey', hides on submit)"
    - "src/capture/VoiceButton.tsx — shadcn voice-capture trigger"
  modified:
    - "src-tauri/Cargo.toml — add tauri-plugin-global-shortcut; optional whisper-rs/cpal behind the `whisper` feature"
    - "src-tauri/src/lib.rs — register global-shortcut plugin + CAPTURE_HOTKEY chord in setup; register capture_voice command (additive alongside tickler)"
    - "src-tauri/tauri.conf.json — define the `capture` window (decorations off, hidden, always-on-top, skip-taskbar)"
    - "src-tauri/src/harness/mod.rs — register voice module (additive)"
    - "src-tauri/src/commands/mod.rs — register voice module (additive)"
    - "src/main.tsx — route ?window=capture to CapturePopup, else App"
    - "src/App.tsx — mount VoiceButton alongside QuickCapture"

key-decisions:
  - "whisper-rs (the [ASSUMED] STT crate, Task 1 package-legitimacy gate) and cpal are OPTIONAL behind a `whisper` cargo feature. The crates.io legitimacy lookup is sandbox-denied (no network), so it cannot be auto-verified — exactly the Task 1 rationale. Rather than block the whole plan or add an unverified always-on dependency, the real backend is feature-gated: the default build + all 16 tests are model-free and download nothing, and the feature is enabled only after the end-of-phase human-verify of whisper-rs."
  - "Capture hotkey chord = CmdOrCtrl+Shift+Space (held as the CAPTURE_HOTKEY const in lib.rs)."
  - "STT model (when the feature is enabled) defaults to a local ggml-base.en-q5_0.bin under models/, overridable via KAIROS_WHISPER_MODEL — official whisper.cpp GGML, never leaves the device."
  - "One frontend bundle serves both windows; the `capture` window loads index.html?window=capture and main.tsx renders only CapturePopup for it. Avoids a second build entry while keeping the popup a dumb shadcn surface."
  - "capabilities/capture.json grants the popup ONLY core:default + global-shortcut:default — no raw SQL, no FS, no extra commands (V4 minimum capabilities, T-00-08). default.json (main window) left unchanged."

requirements-completed: [CAP-05, CAP-03, CAP-04]

# Metrics
duration: ~22min
completed: 2026-06-14
---

# Phase 0 Plan 02: Capture Surface (Hotkey Popup + On-Device Voice) Summary

**Completes the CAP-05 capture surface on the Walking Skeleton's model-free op-log path: a global hotkey (CmdOrCtrl+Shift+Space) summons an always-on-top shadcn quick-capture popup even when the app is unfocused (D-05), and an on-device voice path transcribes mic audio in-process behind a `Transcriber` trait and lands the RAW transcript verbatim as an immutable inbox item with no audio blob retained (D-04/D-06) — both write the same `capture_text` path as quick-text, proven by a mocked-STT test; the real whisper.cpp backend is isolated behind a cargo feature pending the whisper-rs package-legitimacy human-verify.**

## Performance

- **Duration:** ~22 min
- **Completed:** 2026-06-14
- **Tasks:** 4 planned — 2 code tasks executed in full; 2 human-verify checkpoints deferred to the end-of-phase gate (per config `human_verify_mode: end-of-phase`)
- **Files:** 5 created, 7 modified

## Accomplishments

- **Global-hotkey always-on-top popup (D-05):** `tauri-plugin-global-shortcut` 2.3.2 registered; a dedicated `capture` WebviewWindow (decorations off, hidden at launch, always-on-top, skip-taskbar) is summoned by `CmdOrCtrl+Shift+Space` from anywhere. The ordering fix from RESEARCH Pitfall 5 / tauri#9439 is applied: `show()` → `set_focus()` → `set_always_on_top(true)`. The shadcn `CapturePopup` invokes `capture_text(source='hotkey')` and hides its own window so the popup vanishes after capture (Escape also dismisses).
- **On-device voice capture (D-04/D-06):** a `Transcriber` trait runs STT in-process; the `capture_voice` path takes the RAW transcript and writes it **verbatim** through the shared model-free `capture_text(source='voice')` — no trim/casing/punctuation cleanup/LLM enrichment at capture. The audio buffer is borrowed, transcribed, and dropped — **no audio blob is ever persisted** (D-06 / T-00-06).
- **Model-free + supply-chain-safe by construction:** the real backend (`WhisperTranscriber` = cpal mic + whisper-rs whisper.cpp) is behind the `whisper` cargo feature. The default build and the entire 16-test suite are model-free, download no GGML model, and pull in neither whisper-rs nor cpal — so the unverifiable (sandbox-denied) whisper-rs legitimacy check (Task 1) blocks nothing yet stays a real gate before the feature is enabled.
- **Verbatim landing proven:** `voice::transcript_verbatim` uses a `MockTranscriber` returning a casing/punctuation-rich fixed string and asserts the stored payload is byte-identical, `source='voice'`, exactly one op exists (no audio write), and it appears in `v_inbox` next to quick-text.
- **Additive shared-file edits:** all edits to `lib.rs`, `harness/mod.rs`, `commands/mod.rs` are additive alongside Plan 00-03's tickler registrations — tickler module/command lines and the sweep setup are fully preserved.

## Self-Check Results (run truthfully)

| Check | Command | Result |
|-------|---------|--------|
| Rust build (default, model-free) | `cargo build` (src-tauri) | PASS — compiles with global-shortcut 2.3.2; whisper/cpal NOT pulled in |
| Voice test (TDD GREEN) | `cargo test voice::transcript_verbatim` | PASS — 1/1 (transcript byte-identical, source='voice', one op, in v_inbox) |
| Rust tests (full) | `cargo test` | PASS — 16 passed, 0 failed (15 prior + 1 new voice test) |
| Clippy | `cargo clippy -- -D warnings` (via rustup toolchain) | PASS — clean |
| `set_always_on_top` in lib.rs | grep | present (3 hits incl. the ordered call) |
| `global_shortcut`/`on_shortcut` in lib.rs | grep | present |
| `capture` window in tauri.conf.json | grep | present |
| `capabilities/capture.json` exists | test -f | exists |
| CapturePopup invokes source='hotkey' | grep | present |
| No transcript-mutation before write | `grep -rni 'trim\|to_lowercase\|sanitize\|clean' voice.rs` | only doc-comments/asserts — NO mutating code in the path |
| No audio-blob persistence | `grep -rni 'INSERT.*audio\|write.*\.wav\|save.*pcm' src/` | clean (nothing) |
| No hound/.wav | `grep -rni 'hound\|\.wav' src/` | clean (nothing) |
| Voice path calls capture_text | grep voice.rs | present (3 hits) |
| No LLM/network in voice path | `grep -rni 'reqwest\|http\|openai\|llama\|/v1/' voice.rs` | clean (nothing) |
| Frontend typecheck + build | `npm run build` (tsc && vite build) | PASS — 46 modules, dist built |

**Honest tooling note (carried from 00-01/00-03):** clippy was run via the rustup toolchain bin (`PATH="$HOME/.rustup/toolchains/stable-x86_64-apple-darwin/bin:$PATH" cargo clippy`) because a stray Homebrew `/usr/local/bin/cargo-clippy` (rustc 1.71.1) shadows it on PATH — an environment issue, not a code issue.

**Acceptance grep nuance:** the `trim|clean` grep matches only documentation comments and test-assertion strings (e.g. "NO cleanup", "would mangle") — there is no transcript-mutating call in the capture path. Documented rather than reworded so the verbatim guarantee stays visible in the code.

## Task Commits

1. **Task 2: Global-hotkey always-on-top quick-capture popup (D-05)** — `885cd42` (feat)
2. **Task 3: On-device voice capture — verbatim transcript, no audio blob (D-04/D-06)** — `9de1d9b` (feat)

(Task 1 and Task 4 are human-verify checkpoints — no code commit; see Deferred Human-Verify below.)

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking, supply-chain] Feature-gated the unverifiable whisper-rs STT dependency**
- **Found during:** Task 1 (package-legitimacy gate) + Task 3.
- **Issue:** The crates.io legitimacy lookup for `whisper-rs` is sandbox-denied (no network) — it cannot be auto-verified, which is precisely why Task 1 is a blocking human-verify. Adding it as an always-on dependency would (a) act on an unverified [ASSUMED] crate and (b) compile whisper.cpp from source on every build. The package-manager-install exclusion to Rule 3 forbids auto-substituting an alternative.
- **Fix:** Put `whisper-rs` + `cpal` behind an optional `whisper` cargo feature. The default build and the full test suite use `MockTranscriber`, are model-free, and download neither crate. The real `WhisperTranscriber` (and `record_and_capture`) compile only under `--features whisper`, enabled after the end-of-phase human-verify of whisper-rs. This keeps the CODE complete and the build green without blocking on an unverifiable network/supply-chain check.
- **Files:** `src-tauri/Cargo.toml`, `src-tauri/src/harness/voice.rs`, `src-tauri/src/commands/voice.rs`.
- **Commit:** `9de1d9b`.

**2. [Rule 2 - Missing critical functionality] One-bundle window routing for the popup**
- **Found during:** Task 2.
- **Issue:** The `capture` window needs to render only the popup, not the full app shell, but the plan did not specify how a single frontend bundle serves two distinct surfaces.
- **Fix:** The `capture` window loads `index.html?window=capture`; `main.tsx` reads the query param and renders `CapturePopup` for it, `App` otherwise. Keeps the popup a dumb shadcn surface and avoids a second build entry point.
- **Files:** `src-tauri/tauri.conf.json`, `src/main.tsx`.
- **Commit:** `885cd42`.

**Total deviations:** 2 auto-fixed (1 Rule 3 supply-chain isolation, 1 Rule 2 wiring). No architectural changes, no scope creep. No CLAUDE.md violations — only existing shadcn primitives (Button/Input/Card) were used; no new component primitives authored.

## Deferred Human-Verify (end-of-phase gate — `human_verify_mode: end-of-phase`)

Two plan checkpoints are OS-/network-level and cannot run headless. They are **not** blocking the code; run this checklist at the end-of-phase human-verify gate.

### A. Task 1 — whisper-rs package-legitimacy verification (do BEFORE enabling the `whisper` feature)
1. Open the source repo `github.com/tazz4843/whisper-rs`; confirm it is real, recently maintained, and its bindings target whisper.cpp.
   - **Expected:** active repo, releases around 0.16, README documenting whisper.cpp FFI bindings.
2. Confirm the GGML model download path is the official whisper.cpp Hugging Face repo `ggml-org/whisper.cpp` (e.g. `ggml-base.en-q5_0.bin`).
   - **Expected:** model pulled from the official repo only; nothing leaves the device.
3. Confirm a C/C++ toolchain is present (already verified locally: Apple clang 21.0.0 at `/usr/bin/clang`).
4. Place a local model and build the feature: `cargo build --features whisper` (set `KAIROS_WHISPER_MODEL` if not at `models/ggml-base.en-q5_0.bin`).
   - **Expected:** whisper.cpp compiles from source and the crate builds on this hardware.
   - **Resume signal:** type "approved", or name an alternative (e.g. `transcribe-rs`) to swap behind the same `Transcriber` trait.

### B. Task 4 — live hotkey popup + live voice on the target OS (`cargo tauri dev --features whisper`)
1. With ANOTHER app focused, press `CmdOrCtrl+Shift+Space`.
   - **Expected:** the always-on-top popup appears WITHOUT focusing the main app; type a thought, submit; the popup vanishes and the item is in the inbox list.
2. Click "Speak a thought"; grant the macOS microphone permission when prompted; speak a short phrase.
   - **Expected:** the RAW transcript lands verbatim in the inbox with NO cleanup applied.
3. Inspect the app data dir / DB.
   - **Expected:** NO audio file/blob written; exactly one op per voice item.
4. With no other process running (there is no LLM in Phase 0), repeat 1–2.
   - **Expected:** both hotkey and voice capture still succeed (CAP-04).
   - **Resume signal:** type "approved", or describe issues (popup not always-on-top, transcript altered, audio blob found).

**macOS Info.plist note for the live voice run:** add `NSMicrophoneUsageDescription` to the bundle's Info.plist before the live mic test so macOS shows a permission prompt (T-00-06). This is a packaging step for the human-verify run, not required for the headless build/test that ships in these commits.

## Known Stubs

- **`capture_voice` without the `whisper` feature returns a descriptive error** (it cannot record/transcribe without the gated backend). This is intentional, not an unwired stub: the verbatim write path and its test are fully implemented and proven via `MockTranscriber`; the real mic+STT backend is deliberately deferred behind the feature flag pending the Task 1 human-verify (Deviation 1). Enabling `--features whisper` after approval activates live capture with no code change.

## Threat Flags

None. New surface is covered by the plan's threat register: T-00-06 (mic consent / discard audio — the audio buffer is dropped, no blob persisted; `NSMicrophoneUsageDescription` noted for the live run), T-00-07 (whisper-rs supply chain — feature-gated pending the human-verify gate), T-00-08 (popup capabilities — scoped `capabilities/capture.json`, no SQL/FS), T-00-09 (transcript → SQLite via the parameterized `capture_text` path, no string-concat), T-00-10 (transcript not logged).

## Next Phase Readiness

- The full CAP-05 capture surface (quick-text + hotkey popup + voice) now writes the one model-free op-log path; Plan 00-04 (journal) builds on the same envelope with no schema change.
- Remaining before this plan's acceptance is fully closed: the two deferred human-verify items above (whisper-rs legitimacy + live OS hotkey/mic), to be run at the end-of-phase gate.

## Self-Check: PASSED

All five created files exist on disk; both task commits (`885cd42`, `9de1d9b`) are present in git history. Default Rust suite 16/16 green, clippy clean, frontend build clean (46 modules). Working tree clean apart from gitignored build output.

---
*Phase: 00-deterministic-foundation*
*Completed: 2026-06-14*
