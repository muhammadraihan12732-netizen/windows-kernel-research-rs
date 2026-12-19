import type { ReactNode } from "react";
import { cx } from "../lib/ui";

type Tone = "cyan" | "green" | "amber" | "violet" | "red" | "neutral";

const TONES: Record<Tone, string> = {
  cyan: "border-cyan/30 bg-cyan/5 text-cyan",
  green: "border-green/30 bg-green/5 text-green",
  amber: "border-amber/30 bg-amber/5 text-amber",
  violet: "border-violet/30 bg-violet/5 text-violet",
  red: "border-danger/30 bg-danger/5 text-danger",
  neutral: "border-line bg-raised/40 text-ink",
};

export function MetricCard({
  label,
  value,
  hint,
  tone = "neutral",
  icon,
}: {
  label: string;
  value: string | number;
  hint?: string;
  tone?: Tone;
  icon?: ReactNode;
}) {
  return (
    <div className={cx("rounded-xl border p-4 shadow-panel", TONES[tone])}>
      <div className="flex items-start justify-between gap-3">
        <span className="text-[11px] font-semibold uppercase tracking-[0.14em] opacity-80">
          {label}
        </span>
        {icon ? <span className="text-lg opacity-80">{icon}</span> : null}
      </div>
      <div className="mt-2 text-2xl font-semibold tracking-tight text-ink">{value}</div>
      {hint ? <div className="mt-1 text-[11px] text-muted">{hint}</div> : null}
    </div>
  );
}
