//! Voice-capture Tauri command — the UI↔harness seam for on-device STT.
//!
//! The WebView only TRIGGERS this command; it never sees raw audio. The command
//! records mic PCM, transcribes it on-device, lands the verbatim transcript via
//! the shared model-free capture path, and discards the audio (D-06). Real mic
//! capture + whisper.cpp STT live behind the `whisper` cargo feature (gated on
//! the Task 1 human-verify of `whisper-rs`); without it the command returns a
//! clear, non-panicking error so the rest of the app still builds and runs.

use tauri::State;

use crate::commands::AppState;

/// Capture a spoken thought: record ~`duration_secs` of mic audio, transcribe
/// it on-device, and land the raw transcript verbatim in the inbox. Returns the
/// new item id. No audio blob is persisted.
#[tauri::command]
pub fn capture_voice(
    state: State<'_, AppState>,
    duration_secs: Option<u64>,
) -> Result<String, String> {
    let _secs = duration_secs.unwrap_or(8);
    #[cfg(feature = "whisper")]
    {
        crate::harness::voice::record_and_capture(&state.store, &state.actor, _secs)
            .map_err(|e| e.to_string())
    }
    #[cfg(not(feature = "whisper"))]
    {
        let _ = &state; // silence unused warning in the default build
        Err(
            "voice capture requires the on-device 'whisper' feature; \
             build with `--features whisper` after verifying the whisper-rs \
             crate and placing a local GGML model (KAIROS_WHISPER_MODEL)"
                .to_string(),
        )
    }
}
