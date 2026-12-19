import { NavLink } from "react-router-dom";
import { cx } from "../lib/ui";

interface NavItem {
  to: string;
  label: string;
  symbol: string;
}

const NAV_ITEMS: NavItem[] = [
  { to: "/", label: "Dashboard", symbol: "◫" },
  { to: "/ioctl", label: "IOCTL Workbench", symbol: "⌘" },
  { to: "/drivers", label: "Driver Inventory", symbol: "▤" },
  { to: "/integrity", label: "Driver Integrity", symbol: "◇" },
  { to: "/memory", label: "Memory Forensics", symbol: "≋" },
  { to: "/findings", label: "Findings Explorer", symbol: "◉" },
  { to: "/history", label: "Analysis History", symbol: "◷" },
  { to: "/evidence", label: "Evidence Manager", symbol: "▣" },
  { to: "/reports", label: "Reports", symbol: "▥" },
  { to: "/settings", label: "Settings", symbol: "⚙" },
];

export function ApplicationSidebar({ onNavigate }: { onNavigate?: () => void }) {
  return (
    <aside className="flex h-full w-[264px] shrink-0 flex-col border-r border-line bg-panel/80">
      <div className="flex items-center gap-3 border-b border-line px-5 py-5">
        <div className="flex h-10 w-10 items-center justify-center rounded-lg border border-cyan/40 bg-cyan/10 text-lg font-bold text-cyan">
          K
        </div>
        <div className="min-w-0 flex-1">
          <div className="text-sm font-semibold tracking-wide text-ink">KernelLab</div>
          <div className="text-[10px] uppercase tracking-[0.18em] text-muted">
            Windows forensics
          </div>
        </div>
        {onNavigate ? (
          <button
            type="button"
            aria-label="Close navigation"
            className="btn btn-ghost h-8 w-8 shrink-0 p-0 text-base"
            onClick={onNavigate}
          >
            ×
          </button>
        ) : null}
      </div>

      <div className="px-5 pb-2 pt-5 text-[10px] font-semibold uppercase tracking-[0.2em] text-muted/80">
        Workspace
      </div>

      <nav aria-label="Main navigation" className="flex-1 space-y-1 overflow-y-auto px-3 pb-4">
        {NAV_ITEMS.map((item) => (
          <NavLink
            key={item.to}
            to={item.to}
            end={item.to === "/"}
            onClick={onNavigate}
            className={({ isActive }) =>
              cx(
                "flex items-center gap-3 rounded-lg border px-3 py-2 text-sm transition",
                isActive
                  ? "border-cyan/30 bg-cyan/10 text-cyan"
                  : "border-transparent text-muted hover:border-line hover:bg-raised/60 hover:text-ink",
              )
            }
          >
            <span aria-hidden="true" className="w-4 text-center text-[13px]">
              {item.symbol}
            </span>
            <span className="truncate">{item.label}</span>
          </NavLink>
        ))}
      </nav>

      <div className="border-t border-line p-4">
        <div className="rounded-lg border border-line bg-base/60 p-3">
          <div className="flex items-center gap-2 text-[11px] font-semibold text-green">
            <span className="inline-block h-1.5 w-1.5 rounded-full bg-green" />
            READ-ONLY MODE
          </div>
          <p className="mt-1.5 text-[11px] leading-relaxed text-muted">
            No driver loading, kernel memory access, or live IOCTL dispatch. Offline analysis only.
          </p>
        </div>
      </div>
    </aside>
  );
}
