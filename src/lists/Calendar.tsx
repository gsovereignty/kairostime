import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

// A hard calendar commitment. Mirrors the Rust `CalendarRow`. This is a DISTINCT
// concern from the soft tickler (see Someday.tsx): a fixed time commitment the
// tickler sweep NEVER touches. Rendered as its own view so the calendar is
// visibly separate from the tickler landscape (TICK-03, D-08).
export interface CalendarItem {
  id: string;
  text: string;
  start: string | null;
  created_at: string;
}

// Dumb shadcn surface: reads `v_calendar` ONLY through the Tauri command seam,
// never raw SQL (UI is dumb).
export function Calendar() {
  const [items, setItems] = useState<CalendarItem[]>([]);

  const refresh = useCallback(async () => {
    const rows = await invoke<CalendarItem[]>("list_calendar");
    setItems(rows);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-sm font-medium text-muted-foreground">
        Calendar ({items.length})
      </h2>
      {items.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          No fixed commitments. Hard calendar items are separate from the tickler.
        </p>
      ) : (
        items.map((item) => (
          <Card key={item.id}>
            <CardHeader className="p-4">
              <CardTitle className="text-sm font-normal">{item.text}</CardTitle>
            </CardHeader>
            <CardContent className="px-4 pb-3 pt-0">
              <span className="text-xs text-muted-foreground">
                {item.start ?? item.created_at}
              </span>
            </CardContent>
          </Card>
        ))
      )}
    </section>
  );
}
