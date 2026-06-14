import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Card, CardContent } from "@/components/ui/card";

interface QuickCaptureProps {
  onCaptured: () => void | Promise<void>;
}

export function QuickCapture({ onCaptured }: QuickCaptureProps) {
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = text.trim();
    if (!trimmed) return;
    setBusy(true);
    try {
      await invoke("capture_text", { text: trimmed, source: "quicktext" });
      setText("");
      await onCaptured();
    } finally {
      setBusy(false);
    }
  };

  return (
    <Card>
      <CardContent className="pt-6">
        <form onSubmit={submit} className="flex gap-2">
          <Input
            value={text}
            onChange={(e) => setText(e.target.value)}
            placeholder="What's on your mind?"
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
