import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Card, CardContent } from "@/components/ui/card";

/**
 * D-05 — the always-on-top global-hotkey quick-capture popup surface.
 *
 * A dumb shadcn surface: it writes the SAME model-free op-log capture path as
 * quick-text (via the `capture_text` command, here with `source: 'hotkey'`),
 * then hides its own window so the popup vanishes after the thought is captured.
 * No new write logic, no SQL, no model. Escape also dismisses without capturing.
 */
export function CapturePopup() {
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);

  const dismiss = async () => {
    setText("");
    await getCurrentWindow().hide();
  };

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = text.trim();
    if (!trimmed) return;
    setBusy(true);
    try {
      await invoke("capture_text", { text: trimmed, source: "hotkey" });
      setText("");
      // The popup vanishes after the thought is captured (D-05).
      await getCurrentWindow().hide();
    } finally {
      setBusy(false);
    }
  };

  return (
    <Card className="border-0 shadow-none">
      <CardContent className="pt-6">
        <form onSubmit={submit} className="flex gap-2">
          <Input
            value={text}
            onChange={(e) => setText(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Escape") {
                e.preventDefault();
                void dismiss();
              }
            }}
            placeholder="Get it out of your head…"
            autoFocus
          />
          <Button type="submit" disabled={busy || !text.trim()}>
            Capture
          </Button>
        </form>
      </CardContent>
    </Card>
  );
}
