import { cx, formatTimestamp } from "../lib/ui";

export interface TimelineItem {
  id: string;
  title: string;
  detail?: string | null;
  timestamp: string;
  tone?: "cyan" | "green" | "amber" | "red" | "muted";
}

const DOT: Record<NonNullable<TimelineItem["tone"]>, string> = {
  cyan: "bg-cyan",
  green: "bg-green",
  amber: "bg-amber",
  red: "bg-danger",
  muted: "bg-muted",
};

export function ActivityTimeline({
  items,
  emptyMessage = "No activity yet.",
}: {
  items: TimelineItem[];
  emptyMessage?: string;
}) {
  if (items.length === 0) {
    return <div className="px-4 py-8 text-center text-sm text-muted">{emptyMessage}</div>;
  }

  return (
    <ol className="relative space-y-4 pl-5">
      <span className="absolute bottom-1 left-[5px] top-1 w-px bg-line" aria-hidden="true" />
      {items.map((item) => (
        <li key={item.id} className="relative">
          <span
            className={cx(
              "absolute -left-5 top-1.5 h-2.5 w-2.5 rounded-full ring-4 ring-panel",
              DOT[item.tone ?? "cyan"],
            )}
            aria-hidden="true"
          />
          <div className="flex flex-wrap items-baseline justify-between gap-2">
            <span className="text-sm font-medium text-ink">{item.title}</span>
            <time className="text-[11px] text-muted">{formatTimestamp(item.timestamp)}</time>
          </div>
          {item.detail ? (
            <p className="mt-1 break-words text-xs leading-relaxed text-muted">{item.detail}</p>
          ) : null}
        </li>
      ))}
    </ol>
  );
}
