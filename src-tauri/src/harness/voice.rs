//! On-device voice capture (D-04, D-06, CAP-04, CAP-05).
//!
//! Voice capture stays MODEL-FREE of the LLM, fully on-device, and the raw STT
//! transcript IS the immutable inbox item — there is NO cleanup, trimming
//! (beyond the shared capture clamp), casing, punctuation fix, or LLM enrichment
//! at capture time (D-06). The audio buffer is captured transiently, transcribed
//! in-process, and DISCARDED — no audio blob is ever persisted to the DB or
//! filesystem (D-06, T-00-06).
//!
//! Architecture (RESEARCH Pattern 5 / Assumption A5):
//!   * STT runs in-process in Rust via the [`Transcriber`] trait.
//!   * The WebView only TRIGGERS a command; it never sees raw audio.
//!   * The verbatim transcript flows straight into the shared, model-free
//!     [`capture::capture_text`](crate::harness::capture::capture_text) write
//!     path with `source = "voice"` — the same append-only op-log path as
//!     quick-text. No new write logic, no model, no network.
//!
//! The real STT backend ([`WhisperTranscriber`]) is behind the `whisper` cargo
//! feature so the default build and the entire test suite stay model-free and
//! download nothing: the suite uses [`MockTranscriber`]. The `whisper` feature
//! is gated on the human-verify of the [ASSUMED] `whisper-rs` crate (Task 1
//! package-legitimacy gate) before it is enabled in CI/release.

use crate::harness::capture::{self, CaptureError};
use crate::store::ids::{ActorId, ItemId};
use crate::store::Store;

/// On-device speech-to-text abstraction. Implementations transcribe captured
/// PCM audio into text IN-PROCESS, with no LLM and no network. The returned
/// string is treated as the verbatim transcript — callers MUST NOT clean it.
pub trait Transcriber {
    /// Transcribe mono 16-bit/float PCM samples to text. The audio is owned by
    /// the caller and dropped after this returns — no implementation may persist
    /// it. Returns the raw transcript with no post-processing.
    fn transcribe(&self, pcm: &[f32], sample_rate: u32) -> Result<String, VoiceError>;
}

/// Voice capture errors.
#[derive(Debug, thiserror::Error)]
pub enum VoiceError {
    #[error("audio capture failed: {0}")]
    Audio(String),
    #[error("transcription failed: {0}")]
    Transcribe(String),
    #[error("capture write failed")]
    Capture(#[from] CaptureError),
}

/// Transcribe already-captured PCM and write the RAW transcript verbatim into
/// the inbox as one `create_item{kind:capture, source:'voice'}` op.
///
/// This is the seam exercised by [`transcript_verbatim`]: it takes the audio
/// samples plus a [`Transcriber`], transcribes, and writes the result through
/// the shared model-free capture path with NO cleanup. The `pcm` slice is
/// borrowed and never persisted; the caller drops it once this returns (D-06).
pub fn capture_voice(
    store: &Store,
    actor: &ActorId,
    transcriber: &dyn Transcriber,
    pcm: &[f32],
    sample_rate: u32,
) -> Result<ItemId, VoiceError> {
    // On-device STT, in-process, no LLM/network (Assumption A5).
    let transcript = transcriber.transcribe(pcm, sample_rate)?;
    // Write the transcript VERBATIM through the shared capture path. No trim /
    // lowercase / sanitize / enrichment here — `capture_text`'s own clamp only
    // bounds length and rejects empties; it does not rewrite the content (D-06).
    let id = capture::capture_text(store, actor, &transcript, "voice")?;
    // `pcm` is borrowed; it is dropped by the caller. We never store it.
    Ok(id)
}

/// Record from the default input device via `cpal`, run on-device STT via the
/// `whisper` feature, and land the verbatim transcript. Behind the `whisper`
/// feature so the default build / test suite stay model-free and download no
/// GGML model (Task 1 human-verify gate must approve `whisper-rs` first).
#[cfg(feature = "whisper")]
pub fn record_and_capture(
    store: &Store,
    actor: &ActorId,
    duration_secs: u64,
) -> Result<ItemId, VoiceError> {
    let (pcm, sample_rate) = whisper_backend::record_pcm(duration_secs)?;
    let transcriber = whisper_backend::WhisperTranscriber::from_default_model()?;
    let id = capture_voice(store, actor, &transcriber, &pcm, sample_rate)?;
    // `pcm` goes out of scope here — the audio buffer is discarded, never
    // written to disk or DB (D-06, T-00-06).
    Ok(id)
}

/// Real on-device backend: `cpal` microphone capture + `whisper-rs` (whisper.cpp)
/// transcription. Compiled only under the `whisper` feature.
#[cfg(feature = "whisper")]
mod whisper_backend {
    use super::{Transcriber, VoiceError};
    use std::sync::{Arc, Mutex};

    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

    /// Default GGML model path. Override with `KAIROS_WHISPER_MODEL`. The model
    /// is the official quantized whisper.cpp GGML (e.g. `ggml-base.en-q5_0.bin`)
    /// pulled locally from the ggml-org/whisper.cpp Hugging Face repo — it never
    /// leaves the device.
    fn model_path() -> String {
        std::env::var("KAIROS_WHISPER_MODEL")
            .unwrap_or_else(|_| "models/ggml-base.en-q5_0.bin".to_string())
    }

    /// On-device whisper.cpp transcriber. Holds the loaded model context.
    pub struct WhisperTranscriber {
        ctx: WhisperContext,
    }

    impl WhisperTranscriber {
        /// Load the GGML model from [`model_path`]. No network — the model is a
        /// local file.
        pub fn from_default_model() -> Result<Self, VoiceError> {
            let ctx = WhisperContext::new_with_params(
                &model_path(),
                WhisperContextParameters::default(),
            )
            .map_err(|e| VoiceError::Transcribe(format!("model load: {e}")))?;
            Ok(Self { ctx })
        }
    }

    impl Transcriber for WhisperTranscriber {
        fn transcribe(&self, pcm: &[f32], _sample_rate: u32) -> Result<String, VoiceError> {
            let mut state = self
                .ctx
                .create_state()
                .map_err(|e| VoiceError::Transcribe(e.to_string()))?;
            let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
            params.set_print_special(false);
            params.set_print_progress(false);
            params.set_print_realtime(false);
            params.set_print_timestamps(false);
            state
                .full(params, pcm)
                .map_err(|e| VoiceError::Transcribe(e.to_string()))?;
            let n = state
                .full_n_segments()
                .map_err(|e| VoiceError::Transcribe(e.to_string()))?;
            let mut out = String::new();
            for i in 0..n {
                let seg = state
                    .full_get_segment_text(i)
                    .map_err(|e| VoiceError::Transcribe(e.to_string()))?;
                out.push_str(&seg);
            }
            // RAW transcript — no cleanup (D-06). whisper.cpp prefixes a leading
            // space per segment; we return it as-is so the inbox item is byte-
            // faithful to what the model emitted.
            Ok(out)
        }
    }

    /// Capture `duration_secs` of mono f32 PCM from the default input device.
    /// The buffer lives only for the transcription call and is dropped after.
    pub fn record_pcm(duration_secs: u64) -> Result<(Vec<f32>, u32), VoiceError> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| VoiceError::Audio("no default input device".into()))?;
        let config = device
            .default_input_config()
            .map_err(|e| VoiceError::Audio(e.to_string()))?;
        let sample_rate = config.sample_rate().0;
        let buf: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
        let buf_cb = buf.clone();
        let err_fn = |e| eprintln!("voice input stream error: {e}");
        let stream = device
            .build_input_stream(
                &config.into(),
                move |data: &[f32], _| {
                    if let Ok(mut b) = buf_cb.lock() {
                        b.extend_from_slice(data);
                    }
                },
                err_fn,
                None,
            )
            .map_err(|e| VoiceError::Audio(e.to_string()))?;
        stream.play().map_err(|e| VoiceError::Audio(e.to_string()))?;
        std::thread::sleep(std::time::Duration::from_secs(duration_secs));
        drop(stream);
        let pcm = Arc::try_unwrap(buf)
            .map(|m| m.into_inner().unwrap_or_default())
            .unwrap_or_else(|arc| arc.lock().map(|b| b.clone()).unwrap_or_default());
        Ok((pcm, sample_rate))
    }
}

// Test module named so the VALIDATION.md filter `voice::transcript_verbatim`
// matches the test path exactly. Uses MockTranscriber so the suite stays
// model-free (no GGML model download in CI).

#[cfg(test)]
mod transcript_verbatim {
    use super::*;
    use crate::store::ids::new_actor_id;

    /// A test-double transcriber returning a constructor-supplied fixed string,
    /// ignoring the audio. Keeps the suite model-free (no model download).
    struct MockTranscriber {
        transcript: String,
    }

    impl Transcriber for MockTranscriber {
        fn transcribe(&self, _pcm: &[f32], _sample_rate: u32) -> Result<String, VoiceError> {
            Ok(self.transcript.clone())
        }
    }

    /// Given a mocked STT transcript, the voice path writes that EXACT string
    /// verbatim (no trimming/casing/punctuation cleanup/enrichment) as a
    /// `create_item{kind:capture, source:'voice'}` op; re-reading returns the
    /// byte-identical transcript and it appears in v_inbox. No audio is
    /// persisted.
    #[test]
    fn transcript_lands_verbatim_no_audio_blob() {
        let store = Store::open_in_memory().unwrap();
        let actor = new_actor_id();

        // A transcript with internal casing/punctuation that any "cleanup" step
        // would mangle. The shared capture clamp trims only outer whitespace, so
        // we use a transcript with no leading/trailing space to assert true
        // byte-identity of the content.
        let raw = "um, remember to Call Dave about the Q3 thing... maybe";
        let mock = MockTranscriber {
            transcript: raw.to_string(),
        };

        // A dummy audio buffer — proves it is borrowed and never persisted.
        let pcm = vec![0.0f32; 16_000];
        let id = capture_voice(&store, &actor, &mock, &pcm, 16_000).unwrap();

        // Re-read the stored payload: must be byte-identical to the transcript.
        {
            let conn = store.conn.lock().unwrap();
            let payload: String = conn
                .query_row(
                    "SELECT payload FROM items WHERE id = ?1",
                    rusqlite::params![id],
                    |r| r.get(0),
                )
                .unwrap();
            let v: serde_json::Value = serde_json::from_str(&payload).unwrap();
            assert_eq!(
                v["text"], raw,
                "voice transcript must be stored verbatim — no cleanup at capture (D-06)"
            );
            let source: String = conn
                .query_row(
                    "SELECT source FROM items WHERE id = ?1",
                    rusqlite::params![id],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(source, "voice", "voice capture must record source='voice'");

            // No audio blob anywhere: no column/table holds the PCM. The schema
            // has no audio column, and exactly one op exists for the item (the
            // create_item) — no separate audio-persistence write.
            let n_ops: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM op_log WHERE target = ?1",
                    rusqlite::params![id],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(n_ops, 1, "voice capture must emit exactly one op (no audio write)");
        }

        // It surfaces in v_inbox alongside quick-text captures.
        let inbox = store.list_inbox().unwrap();
        assert!(
            inbox.iter().any(|r| r.id == id && r.text == raw),
            "voice capture must land verbatim in v_inbox"
        );
    }
}
