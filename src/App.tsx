import { useCallback, useEffect, useState } from "react";
import { QuickCapture } from "@/capture/QuickCapture";
import { VoiceButton } from "@/capture/VoiceButton";
import { Inbox } from "@/lists/Inbox";
import { Journal } from "@/journal/Journal";
import { ModelFreeIndicator } from "@/components/ModelFreeIndicator";
import { invoke } from "@tauri-apps/api/core";

export interface InboxItem {
  id: string;
  text: string;
  created_at: string;
}

export default function App() {
  const [items, setItems] = useState<InboxItem[]>([]);

  const refresh = useCallback(async () => {
    const rows = await invoke<InboxItem[]>("list_inbox");
    setItems(rows);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return (
    <main className="mx-auto flex max-w-2xl flex-col gap-6 p-6">
      <header>
        <h1 className="text-xl font-semibold tracking-tight">Kairostime</h1>
        <p className="text-sm text-muted-foreground">
          Get it out of your head. One append-only inbox you own.
        </p>
        <ModelFreeIndicator />
      </header>
      <QuickCapture onCaptured={refresh} />
      <VoiceButton onCaptured={refresh} />
      <Inbox items={items} />
      <Journal />
    </main>
  );
}
