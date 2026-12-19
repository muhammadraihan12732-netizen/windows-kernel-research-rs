import type { Severity } from "../types/models";
import { cx } from "../lib/ui";

const TONE: Record<Severity, string> = {
  critical: "border-danger/40 bg-danger/15 text-danger",
  high: "border-amber/40 bg-amber/15 text-amber",
  medium: "border-cyan/40 bg-cyan/15 text-cyan",
  low: "border-green/40 bg-green/15 text-green",
  info: "border-violet/40 bg-violet/15 text-violet",
};

const LABEL: Record<Severity, string> = {
  critical: "Critical",
  high: "High",
  medium: "Medium",
  low: "Low",
  info: "Info",
};

export function SeverityBadge({ severity }: { severity: Severity }) {
  return (
    <span
      className={cx(
        "inline-flex items-center rounded-full border px-2.5 py-0.5 text-[10px] font-bold uppercase tracking-[0.08em]",
        TONE[severity],
      )}
    >
      {LABEL[severity]}
    </span>
  );
}
