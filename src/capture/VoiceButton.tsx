import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";

interface VoiceButtonProps {
  onCaptured: () => void | Promise<void>;
}

/**
 * D-04/D-06 — the on-device voice-capture trigger.
 *
 * A dumb shadcn surface: it only TRIGGERS the `capture_voice` command and
 * refreshes the inbox. All audio capture + on-device STT happen in the Rust
 * harness; the WebView never touches raw audio (RESEARCH Pattern 5). The raw
 * transcript lands verbatim in the same inbox as quick-text — no cleanup here.
 */
export function VoiceButton({ onCaptured }: VoiceButtonProps) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const speak = async () => {
    setBusy(true);
    setError(null);
    try {
      await invoke("capture_voice", { durationSecs: 8 });
      await onCaptured();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex flex-col gap-1">
      <Button type="button" variant="outline" onClick={speak} disabled={busy}>
        {busy ? "Listening…" : "Speak a thought"}
      </Button>
      {error ? (
        <p className="text-xs text-muted-foreground">{error}</p>
      ) : null}
    </div>
  );
}
