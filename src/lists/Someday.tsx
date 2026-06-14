import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

// A soft tickler-deferred Someday/Maybe item. Mirrors the Rust `SomedayRow`.
// This is the SOFT, reversible tickler concern — visibly distinct from the hard
// calendar (see Calendar.tsx). The tickler silently resurfaces these once due.
export interface SomedayItem {
  id: string;
  kind: string;
  text: string;
  defer_until: string | null;
  created_at: string;
}

// Dumb shadcn surface: reads `v_someday` ONLY through the Tauri command seam,
// never raw SQL (UI is dumb).
export function Someday() {
  const [items, setItems] = useState<SomedayItem[]>([]);

  const refresh = useCallback(async () => {
    const rows = await invoke<SomedayItem[]>("list_someday");
    setItems(rows);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-sm font-medium text-muted-foreground">
        Someday / Maybe ({items.length})
      </h2>
      {items.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          Nothing deferred. Items you tickle for later show up here.
        </p>
      ) : (
        items.map((item) => (
          <Card key={item.id}>
            <CardHeader className="p-4">
              <CardTitle className="text-sm font-normal">{item.text}</CardTitle>
            </CardHeader>
            <CardContent className="px-4 pb-3 pt-0">
              <span className="text-xs text-muted-foreground">
                {item.defer_until
                  ? `Tickles back ${item.defer_until}`
                  : "Deferred"}
              </span>
            </CardContent>
          </Card>
        ))
      )}
    </section>
  );
}
