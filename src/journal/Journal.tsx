import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { JournalPrompt } from "@/journal/JournalPrompt";

// A re-readable journal entry. Mirrors the Rust `JournalRow`. Each entry is a
// plain artifact carrying provenance (source_signal + observed_at) so it can
// later be corrected (REFL-02, DATA-06).
export interface JournalEntry {
  id: string;
  text: string;
  source_signal: string | null;
  observed_at: string | null;
  created_at: string;
}

// Dumb shadcn surface (existing components only): the journal is ALWAYS available
// to write — a textarea compose box + a card-based re-read list. It reads/writes
// `v_journal` ONLY through the Tauri command seam, never raw SQL (UI is dumb).
export function Journal() {
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const [entries, setEntries] = useState<JournalEntry[]>([]);

  const refresh = useCallback(async () => {
    const rows = await invoke<JournalEntry[]>("list_journal");
    setEntries(rows);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const submit = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = text.trim();
    if (!trimmed) return;
    setBusy(true);
    try {
      await invoke("write_journal_entry", { text: trimmed });
      setText("");
      await refresh();
    } finally {
      setBusy(false);
    }
  };

  // Tapping the gentle once-a-day prompt seeds the compose box — never forced.
  const usePrompt = useCallback((prompt: string) => {
    setText((current) => (current.trim() ? current : `${prompt}\n\n`));
  }, []);

  return (
    <section className="flex flex-col gap-4">
      <h2 className="text-sm font-medium text-muted-foreground">Journal</h2>

      <JournalPrompt onUse={usePrompt} />

      <Card>
        <CardContent className="pt-6">
          <form onSubmit={submit} className="flex flex-col gap-2">
            <Textarea
              value={text}
              onChange={(e) => setText(e.target.value)}
              placeholder="Write whatever's on your mind. It stays yours, plainly re-readable."
              rows={4}
            />
            <div className="flex justify-end">
              <Button type="submit" disabled={busy || !text.trim()}>
                Save entry
              </Button>
            </div>
          </form>
        </CardContent>
      </Card>

      {entries.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          No entries yet. Whatever you write here is kept as a plain, re-readable
          note you own.
        </p>
      ) : (
        entries.map((entry) => (
          <Card key={entry.id}>
            <CardHeader className="p-4">
              <CardTitle className="text-xs font-normal text-muted-foreground">
                {(entry.observed_at ?? entry.created_at).slice(0, 10)}
              </CardTitle>
            </CardHeader>
            <CardContent className="px-4 pb-4 pt-0">
              <p className="whitespace-pre-wrap text-sm">{entry.text}</p>
            </CardContent>
          </Card>
        ))
      )}
    </section>
  );
}
