import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";

interface JournalPromptProps {
  // Tapping "Reflect" hands the prompt text up to the compose box. Never forced.
  onUse: (prompt: string) => void;
}

// localStorage key tracking the last day (YYYY-MM-DD) the prompt was dismissed,
// so it appears at MOST once a day — quietness is a feature (D-11). Local UI
// bookkeeping only; not synced item data.
const DISMISS_KEY = "kairostime.journalPrompt.dismissedDay";

function todayKey(): string {
  return new Date().toISOString().slice(0, 10);
}

// A gentle, DISMISSIBLE once-a-day prompt (D-10/D-11). Built from existing shadcn
// primitives only (Card + Button — no Dialog primitive exists and CLAUDE.md
// forbids authoring new component primitives): a quiet inline card, never a modal
// nag. The prompt text is the deterministic, model-free rotation from the harness.
export function JournalPrompt({ onUse }: JournalPromptProps) {
  const [prompt, setPrompt] = useState<string | null>(null);
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    let cancelled = false;
    // Only fetch + show if it has not already been dismissed today (gentle).
    if (localStorage.getItem(DISMISS_KEY) === todayKey()) return;
    invoke<string>("todays_journal_prompt")
      .then((p) => {
        if (!cancelled) {
          setPrompt(p);
          setVisible(true);
        }
      })
      .catch(() => {
        // Silent: a missing prompt must never nag or error in the user's face.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const dismiss = useCallback(() => {
    localStorage.setItem(DISMISS_KEY, todayKey());
    setVisible(false);
  }, []);

  if (!visible || !prompt) return null;

  return (
    <Card className="border-dashed">
      <CardContent className="flex items-center justify-between gap-3 py-3">
        <p className="text-sm text-muted-foreground">{prompt}</p>
        <div className="flex shrink-0 gap-2">
          <Button
            variant="ghost"
            size="sm"
            onClick={() => {
              onUse(prompt);
              dismiss();
            }}
          >
            Reflect
          </Button>
          <Button variant="ghost" size="sm" onClick={dismiss}>
            Not now
          </Button>
        </div>
      </CardContent>
    </Card>
  );
}
