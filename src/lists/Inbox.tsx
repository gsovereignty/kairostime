import type { InboxItem } from "@/App";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

interface InboxProps {
  items: InboxItem[];
}

export function Inbox({ items }: InboxProps) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-sm font-medium text-muted-foreground">
        Inbox ({items.length})
      </h2>
      {items.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          Nothing captured yet. Type a thought above.
        </p>
      ) : (
        items.map((item) => (
          <Card key={item.id}>
            <CardHeader className="p-4">
              <CardTitle className="text-sm font-normal">{item.text}</CardTitle>
            </CardHeader>
            <CardContent className="px-4 pb-3 pt-0">
              <span className="text-xs text-muted-foreground">
                {item.created_at}
              </span>
            </CardContent>
          </Card>
        ))
      )}
    </section>
  );
}
