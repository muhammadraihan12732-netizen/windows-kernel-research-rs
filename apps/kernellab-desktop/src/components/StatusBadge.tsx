import { cx, humanize } from "../lib/ui";

const TONE_BY_STATUS: Record<string, string> = {
  ok: "border-green/30 bg-green/10 text-green",
  healthy: "border-green/30 bg-green/10 text-green",
  running: "border-green/30 bg-green/10 text-green",
  completed: "border-green/30 bg-green/10 text-green",
  valid: "border-green/30 bg-green/10 text-green",
  active: "border-green/30 bg-green/10 text-green",
  queued: "border-amber/30 bg-amber/10 text-amber",
  acknowledged: "border-amber/30 bg-amber/10 text-amber",
  warning: "border-amber/30 bg-amber/10 text-amber",
  stopped: "border-line bg-raised text-muted",
  disabled: "border-line bg-raised text-muted",
  cancelled: "border-line bg-raised text-muted",
  unknown: "border-line bg-raised text-muted",
  failed: "border-danger/30 bg-danger/10 text-danger",
  invalid: "border-danger/30 bg-danger/10 text-danger",
  error: "border-danger/30 bg-danger/10 text-danger",
  rejected: "border-danger/30 bg-danger/10 text-danger",
};

export function StatusBadge({ status, label }: { status: string; label?: string }) {
  const normalized = status.toLowerCase();
  return (
    <span
      className={cx(
        "inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-semibold",
        TONE_BY_STATUS[normalized] ?? "border-cyan/30 bg-cyan/10 text-cyan",
      )}
    >
      <span className="inline-block h-1.5 w-1.5 rounded-full bg-current" />
      {label ?? humanize(status)}
    </span>
  );
}
