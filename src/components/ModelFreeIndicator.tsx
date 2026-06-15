import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Card } from "@/components/ui/card";

/**
 * D-15/D-16/D-17/MODEL-05 — the quiet "running model-free" indicator.
 *
 * A dumb shadcn surface (mirroring VoiceButton): it `invoke`s the
 * `availability_status` command to read the model-reachability flag, holds it in
 * state, and listens for the transition-only `"model-returned"` event the Rust
 * probe timer emits so it re-checks the moment the model comes back. ALL
 * availability logic lives in Rust; this component never probes anything itself
 * (D-16).
 *
 * It is QUIET and PERSISTENT: when the model is reachable it renders nothing;
 * when unreachable it shows a thin, muted status line explaining why AI
 * affordances are absent — no modal, no nag (D-15). It composes only the
 * existing shadcn `Card` primitive plus muted text; it authors NO new primitive
 * under src/components/ui/ (this is the thin feature component D-20 allows,
 * exactly like VoiceButton/JournalPrompt).
 */
export function ModelFreeIndicator() {
  const [reachable, setReachable] = useState<boolean | null>(null);

  useEffect(() => {
    let cancelled = false;

    const refresh = async () => {
      try {
        const ok = await invoke<boolean>("availability_status");
        if (!cancelled) setReachable(ok);
      } catch {
        // If the command is unavailable, treat as model-free (degrade quietly).
        if (!cancelled) setReachable(false);
      }
    };

    refresh();

    // Re-check the flag the instant the model becomes reachable again
    // (transition-only event from the Rust probe timer).
    const unlistenPromise = listen("model-returned", () => {
      refresh();
    });

    return () => {
      cancelled = true;
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  // Quiet by default: nothing to show while reachable (or before the first probe).
  if (reachable !== false) {
    return null;
  }

  return (
    <Card className="px-3 py-2">
      <p className="text-xs text-muted-foreground">
        Running model-free — AI features are paused until a local model is
        reachable. Capture and your lists keep working.
      </p>
    </Card>
  );
}
