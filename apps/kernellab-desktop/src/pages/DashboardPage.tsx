import { Link } from "react-router-dom";
import { useQuery } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { DashboardCard } from "../components/DashboardCard";
import { MetricCard } from "../components/MetricCard";
import { DataTable, type DataColumn } from "../components/DataTable";
import { SeverityBadge } from "../components/SeverityBadge";
import { StatusBadge } from "../components/StatusBadge";
import { ActivityTimeline } from "../components/ActivityTimeline";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { formatTimestamp, humanize } from "../lib/ui";
import type { FindingRecord, SeverityCounts } from "../types/models";

const SEVERITY_ROWS: Array<{ key: Exclude<keyof SeverityCounts, "total">; label: string; bar: string }> = [
  { key: "critical", label: "Critical", bar: "bg-danger" },
  { key: "high", label: "High", bar: "bg-amber" },
  { key: "medium", label: "Medium", bar: "bg-cyan" },
  { key: "low", label: "Low", bar: "bg-green" },
  { key: "info", label: "Info", bar: "bg-violet" },
];

export function DashboardPage() {
  const dashboard = useQuery({
    queryKey: queryKeys.dashboard,
    queryFn: api.dashboard,
    refetchInterval: 10_000,
  });
  const audit = useQuery({
    queryKey: queryKeys.audit(6),
    queryFn: () => api.audit(6),
  });

  if (dashboard.isLoading) {
    return <LoadingState label="Loading dashboard posture…" />;
  }

  if (dashboard.error) {
    return <ErrorState error={dashboard.error} onRetry={() => void dashboard.refetch()} />;
  }

  const data = dashboard.data;
  if (!data) {
    return <ErrorState error="Dashboard returned no data." onRetry={() => void dashboard.refetch()} />;
  }

  const maxSeverity = Math.max(1, ...SEVERITY_ROWS.map((row) => data.severity[row.key]));

  const columns: Array<DataColumn<FindingRecord>> = [
    {
      key: "severity",
      header: "Severity",
      render: (row) => <SeverityBadge severity={row.severity} />,
    },
    {
      key: "rule",
      header: "Rule",
      render: (row) => <span className="mono text-cyan">{row.rule_id}</span>,
    },
    {
      key: "title",
      header: "Finding",
      render: (row) => (
        <div>
          <div className="text-sm text-ink">{row.title}</div>
          <div className="text-[11px] text-muted">{humanize(row.source)}</div>
        </div>
      ),
    },
    {
      key: "status",
      header: "Status",
      render: (row) => <StatusBadge status={row.status} />,
    },
  ];

  const timeline = (audit.data ?? []).map((event) => ({
    id: event.id,
    title: humanize(event.event),
    detail: event.detail,
    timestamp: event.created_at,
    tone:
      event.event.includes("fail") || event.event.includes("error")
        ? ("red" as const)
        : event.event.includes("analyze") || event.event.includes("import")
          ? ("cyan" as const)
          : ("green" as const),
  }));

  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <MetricCard
          label="Total findings"
          value={data.total_findings}
          hint={`${data.open_findings} still open`}
          tone="cyan"
          icon="◉"
        />
        <MetricCard
          label="Drivers observed"
          value={data.driver_count}
          hint={data.last_inventory_at ? `Inventory ${formatTimestamp(data.last_inventory_at)}` : "No inventory yet"}
          tone="violet"
          icon="▤"
        />
        <MetricCard
          label="Evidence files"
          value={data.evidence_count}
          hint={data.last_analysis_at ? `Analyzed ${formatTimestamp(data.last_analysis_at)}` : "No analysis yet"}
          tone="green"
          icon="▣"
        />
        <MetricCard
          label="Jobs"
          value={`${data.completed_jobs}/${data.running_jobs}/${data.failed_jobs}`}
          hint="completed / running / failed"
          tone={data.failed_jobs > 0 ? "red" : "amber"}
          icon="◷"
        />
      </div>

      <div className="grid gap-5 xl:grid-cols-3">
        <DashboardCard
          className="xl:col-span-2"
          title="Recent findings"
          subtitle="Highest severity first"
          action={
            <Link to="/findings" className="btn btn-ghost px-2.5 py-1 text-xs">
              Open explorer
            </Link>
          }
        >
          <DataTable
            columns={columns}
            rows={data.recent_findings}
            rowKey={(row) => row.id}
            dense
            emptyMessage="No findings recorded yet. Run an IOCTL, integrity, or memory analysis."
          />
        </DashboardCard>

        <div className="space-y-5">
          <DashboardCard title="Severity distribution" subtitle={`${data.total_findings} findings`}>
            <div className="space-y-3">
              {SEVERITY_ROWS.map((row) => {
                const value = data.severity[row.key];
                return (
                  <div key={row.key}>
                    <div className="mb-1 flex items-center justify-between text-[11px] text-muted">
                      <span>{row.label}</span>
                      <span className="mono text-ink">{value}</span>
                    </div>
                    <div className="h-1.5 overflow-hidden rounded-full bg-base">
                      <div
                        className={`h-full rounded-full ${row.bar}`}
                        style={{ width: `${Math.round((value / maxSeverity) * 100)}%` }}
                      />
                    </div>
                  </div>
                );
              })}
            </div>
          </DashboardCard>

          <DashboardCard title="Safety posture">
            <div className="flex items-center gap-2">
              <StatusBadge status={data.health.status} />
              <span className="text-xs text-muted">{data.health.read_only ? "Read-only enforced" : "Write mode"}</span>
            </div>
            <p className="mt-2 text-xs leading-relaxed text-muted">{data.health.message}</p>
            <div className="mt-3 grid grid-cols-2 gap-2 text-[11px] text-muted">
              <div className="rounded-lg border border-line bg-base/50 p-2">
                <div className="uppercase tracking-wide">IOCTL dispatch</div>
                <div className="mt-0.5 text-green">disabled</div>
              </div>
              <div className="rounded-lg border border-line bg-base/50 p-2">
                <div className="uppercase tracking-wide">Kernel access</div>
                <div className="mt-0.5 text-green">offline</div>
              </div>
            </div>
          </DashboardCard>
        </div>
      </div>

      <div className="grid gap-5 xl:grid-cols-3">
        <DashboardCard
          className="xl:col-span-2"
          title="Recent activity"
          subtitle="Audit trail (latest six)"
        >
          <ActivityTimeline
            items={timeline}
            emptyMessage="No audit events yet. Import evidence or run an analysis."
          />
        </DashboardCard>

        <DashboardCard title="Quick actions" subtitle="Read-only workflows">
          <div className="grid gap-2">
            <Link to="/ioctl" className="btn btn-muted justify-start">
              ⌘ Decode an IOCTL contract
            </Link>
            <Link to="/drivers" className="btn btn-muted justify-start">
              ▤ Collect or import driver inventory
            </Link>
            <Link to="/memory" className="btn btn-muted justify-start">
              ≋ Start memory forensics analysis
            </Link>
            <Link to="/reports" className="btn btn-muted justify-start">
              ▥ Generate an analyst report
            </Link>
          </div>
        </DashboardCard>
      </div>
    </div>
  );
}
