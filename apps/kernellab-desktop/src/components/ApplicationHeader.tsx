import type { ReactNode } from "react";
import { useLocation } from "react-router-dom";

const TITLES: Array<{ prefix: string; title: string; subtitle: string }> = [
  { prefix: "/ioctl", title: "IOCTL Workbench", subtitle: "Decode, encode, and review CTL_CODE design contracts." },
  { prefix: "/drivers", title: "Driver Inventory", subtitle: "Read-only CIM collection, import, and baseline export." },
  { prefix: "/integrity", title: "Driver Integrity", subtitle: "SHA-256 enrichment and baseline deviation review." },
  { prefix: "/memory", title: "Memory Forensics", subtitle: "Synthetic evidence analysis with live job progress." },
  { prefix: "/findings", title: "Findings Explorer", subtitle: "Triage, search, and update analyst workflow state." },
  { prefix: "/history", title: "Analysis History", subtitle: "Job lifecycle, cancellation, and recent activity." },
  { prefix: "/evidence", title: "Evidence Manager", subtitle: "Hash-verified, size-bounded evidence imports." },
  { prefix: "/reports", title: "Reports", subtitle: "Deterministic JSON and self-contained HTML exports." },
  { prefix: "/settings", title: "Settings", subtitle: "Read-only guardrails, logging, and database policy." },
  { prefix: "/", title: "Dashboard", subtitle: "Unified posture across IOCTL, drivers, integrity, and memory." },
];

export function ApplicationHeader({
  actions,
  onOpenNavigation,
}: {
  actions?: ReactNode;
  onOpenNavigation?: () => void;
}) {
  const location = useLocation();
  const meta =
    TITLES.find((item) => item.prefix !== "/" && location.pathname.startsWith(item.prefix)) ??
    TITLES[TITLES.length - 1];

  const today = new Date().toLocaleDateString(undefined, {
    weekday: "short",
    year: "numeric",
    month: "short",
    day: "2-digit",
  });

  return (
    <header className="sticky top-0 z-30 flex min-h-[64px] items-center justify-between gap-3 border-b border-line bg-base/85 px-4 py-3 backdrop-blur sm:px-6">
      <div className="flex min-w-0 items-center gap-3">
        {onOpenNavigation ? (
          <button
            type="button"
            aria-label="Open navigation"
            aria-haspopup="dialog"
            aria-controls="mobile-navigation"
            className="btn btn-ghost h-9 w-9 shrink-0 p-0 lg:hidden"
            onClick={onOpenNavigation}
          >
            <svg aria-hidden="true" viewBox="0 0 24 24" className="h-5 w-5" fill="none" stroke="currentColor" strokeWidth="1.8">
              <path d="M4 7h16M4 12h16M4 17h16" strokeLinecap="round" />
            </svg>
          </button>
        ) : null}
        <div className="min-w-0">
          <h1 className="truncate text-base font-semibold text-ink sm:text-lg">{meta.title}</h1>
          <p className="truncate text-xs text-muted">{meta.subtitle}</p>
        </div>
      </div>

      <div className="flex shrink-0 items-center gap-2 sm:gap-3">
        {actions}
        <span className="hidden rounded-full border border-line bg-panel px-3 py-1 text-[11px] text-muted xl:inline-flex">
          {today}
        </span>
        <span className="hidden items-center gap-2 rounded-full border border-green/30 bg-green/10 px-3 py-1 text-[11px] font-semibold text-green sm:inline-flex">
          <span className="inline-block h-1.5 w-1.5 rounded-full bg-green" />
          DEFENSIVE
        </span>
      </div>
    </header>
  );
}
