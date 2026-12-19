import type { ReactNode } from "react";

export function FilterPanel({
  title = "Filters",
  children,
  onReset,
}: {
  title?: string;
  children: ReactNode;
  onReset?: () => void;
}) {
  return (
    <div className="panel">
      <div className="panel-header">
        <h2 className="text-xs font-semibold uppercase tracking-[0.14em] text-muted">{title}</h2>
        {onReset ? (
          <button type="button" className="btn btn-ghost px-2 py-1 text-xs" onClick={onReset}>
            Reset
          </button>
        ) : null}
      </div>
      <div className="grid gap-3 p-4 sm:grid-cols-2 xl:grid-cols-4">{children}</div>
    </div>
  );
}
