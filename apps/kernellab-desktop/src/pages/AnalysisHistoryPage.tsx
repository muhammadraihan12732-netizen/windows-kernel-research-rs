import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { DashboardCard } from "../components/DashboardCard";
import { MetricCard } from "../components/MetricCard";
import { DataTable, type DataColumn } from "../components/DataTable";
import { StatusBadge } from "../components/StatusBadge";
import { ActivityTimeline } from "../components/ActivityTimeline";
import { ConfirmationDialog } from "../components/ConfirmationDialog";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { EmptyState } from "../components/EmptyState";
import { formatCommandError } from "../services/tauri";
import { formatTimestamp, humanize, percent } from "../lib/ui";
import type { JobRecord } from "../types/models";

export function AnalysisHistoryPage() {
  const client = useQueryClient();
  const [cancelTarget, setCancelTarget] = useState<JobRecord | null>(null);
  const [warning, setWarning] = useState<string | null>(null);

  const jobs = useQuery({
    queryKey: queryKeys.jobs(100),
    queryFn: () => api.jobs(100),
    refetchInterval: 5_000,
  });
  const audit = useQuery({ queryKey: queryKeys.audit(20), queryFn: () => api.audit(20) });

  const cancel = useMutation({
    mutationFn: (id: string) => api.cancelJob(id),
    onSuccess: () => {
      setCancelTarget(null);
      setWarning(null);
      void client.invalidateQueries({ queryKey: ["jobs"] });
      void client.invalidateQueries({ queryKey: ["audit"] });
      void client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
    onError: (error) => {
      setCancelTarget(null);
      setWarning(formatCommandError(error));
    },
  });

  const rows = jobs.data ?? [];
  const running = rows.filter((job) => job.state === "running" || job.state === "queued").length;
  const completed = rows.filter((job) => job.state === "completed").length;
  const failed = rows.filter((job) => job.state === "failed").length;

  const columns: Array<DataColumn<JobRecord>> = [
    {
      key: "kind",
      header: "Job",
      render: (row) => (
        <div>
          <div className="text-xs text-ink">{humanize(row.kind)}</div>
          <div className="mono text-[10px] text-muted">{row.id}</div>
        </div>
      ),
    },
    { key: "state", header: "State", render: (row) => <StatusBadge status={row.state} /> },
    {
      key: "progress",
      header: "Progress",
      render: (row) => (
        <div className="w-32">
          <div className="mb-1 flex items-center justify-between text-[10px] text-muted">
            <span>{humanize(row.progress.stage)}</span>
            <span className="mono text-ink">{percent(row.progress.percent)}%</span>
          </div>
          <div className="h-1.5 overflow-hidden rounded-full bg-base">
            <div
              className={
                row.state === "failed"
                  ? "h-full rounded-full bg-danger"
                  : row.state === "cancelled"
                    ? "h-full rounded-full bg-muted"
                    : "h-full rounded-full bg-cyan"
              }
              style={{ width: `${percent(row.progress.percent)}%` }}
            />
          </div>
        </div>
      ),
    },
    {
      key: "request",
      header: "Request",
      render: (row) => (
        <span className="mono block max-w-[240px] truncate text-[11px] text-muted">
          {row.request_summary ?? "—"}
        </span>
      ),
    },
    {
      key: "created",
      header: "Created",
      render: (row) => <span className="text-[11px] text-muted">{formatTimestamp(row.created_at)}</span>,
    },
    {
      key: "actions",
      header: "",
      render: (row) =>
        row.state === "queued" || row.state === "running" ? (
          <button
            type="button"
            className="btn btn-danger px-2 py-0.5 text-[11px]"
            onClick={(event) => {
              event.stopPropagation();
              setCancelTarget(row);
            }}
          >
            Cancel
          </button>
        ) : row.error ? (
          <span className="mono text-[10px] text-danger" title={row.error.message}>
            {row.error.code}
          </span>
        ) : null,
    },
  ];

  const timeline = (audit.data ?? []).map((event) => ({
    id: event.id,
    title: humanize(event.event),
    detail: event.detail,
    timestamp: event.created_at,
    tone: event.event.includes("fail")
      ? ("red" as const)
      : event.event.includes("cancel")
        ? ("amber" as const)
        : ("cyan" as const),
  }));

  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <MetricCard label="Jobs listed" value={rows.length} hint="most recent 100" tone="cyan" icon="◷" />
        <MetricCard label="In flight" value={running} hint="queued or running" tone="amber" icon="…" />
        <MetricCard label="Completed" value={completed} hint="terminal success" tone="green" icon="✓" />
        <MetricCard label="Failed" value={failed} hint="terminal error" tone={failed > 0 ? "red" : "neutral"} icon="!" />
      </div>

      {warning ? (
        <div className="rounded-lg border border-danger/30 bg-danger/5 p-3 text-xs text-danger">
          {warning}
        </div>
      ) : null}

      <DashboardCard
        title="Job history"
        subtitle="Persisted job lifecycle. Running jobs update automatically."
        action={
          <button
            type="button"
            className="btn btn-ghost px-2.5 py-1 text-xs"
            onClick={() => void jobs.refetch()}
            disabled={jobs.isFetching}
          >
            {jobs.isFetching ? "Refreshing…" : "Refresh"}
          </button>
        }
      >
        {jobs.isLoading ? (
          <LoadingState label="Loading jobs…" />
        ) : jobs.error ? (
          <ErrorState error={jobs.error} onRetry={() => void jobs.refetch()} />
        ) : (
          <DataTable
            columns={columns}
            rows={rows}
            rowKey={(row) => row.id}
            dense
            emptyMessage="No jobs recorded yet. Start a memory analysis or integrity comparison."
          />
        )}
      </DashboardCard>

      <DashboardCard title="Audit trail" subtitle="Security-relevant actions, newest first">
        {audit.isLoading ? (
          <LoadingState label="Loading audit events…" />
        ) : audit.error ? (
          <ErrorState error={audit.error} onRetry={() => void audit.refetch()} />
        ) : timeline.length === 0 ? (
          <EmptyState title="No audit events" description="Actions such as imports and analyses are recorded here." />
        ) : (
          <ActivityTimeline items={timeline} />
        )}
      </DashboardCard>

      <ConfirmationDialog
        open={cancelTarget != null}
        title="Cancel this job?"
        description={
          cancelTarget
            ? `${humanize(cancelTarget.kind)} will stop at the next cooperative checkpoint. This cannot be undone.`
            : ""
        }
        confirmLabel="Cancel job"
        tone="danger"
        busy={cancel.isPending}
        onConfirm={() => {
          if (cancelTarget) cancel.mutate(cancelTarget.id);
        }}
        onCancel={() => setCancelTarget(null)}
      />
    </div>
  );
}
