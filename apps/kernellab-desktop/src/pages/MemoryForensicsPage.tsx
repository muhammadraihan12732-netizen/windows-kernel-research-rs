import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { useJobProgress } from "../hooks/useJobProgress";
import { DashboardCard } from "../components/DashboardCard";
import { MetricCard } from "../components/MetricCard";
import { DataTable, type DataColumn } from "../components/DataTable";
import { SeverityBadge } from "../components/SeverityBadge";
import { StatusBadge } from "../components/StatusBadge";
import { JobProgressPanel } from "../components/JobProgressPanel";
import { ConfirmationDialog } from "../components/ConfirmationDialog";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { EmptyState } from "../components/EmptyState";
import { formatCommandError } from "../services/tauri";
import { formatTimestamp, humanize } from "../lib/ui";
import type { FindingRecord, JobRecord } from "../types/models";

export function MemoryForensicsPage() {
  const client = useQueryClient();
  const { byJob } = useJobProgress();

  const [evidencePath, setEvidencePath] = useState(
    "crates/module-05-memory-forensics/data/sample_evidence.json",
  );
  const [inventoryPath, setInventoryPath] = useState("");
  const [outputPath, setOutputPath] = useState("");
  const [actionError, setActionError] = useState<string | null>(null);
  const [currentJob, setCurrentJob] = useState<JobRecord | null>(null);
  const [cancelTarget, setCancelTarget] = useState<string | null>(null);

  const result = useQuery({ queryKey: queryKeys.memory, queryFn: api.memoryResult });
  const jobs = useQuery({ queryKey: queryKeys.jobs(10), queryFn: () => api.jobs(10) });

  const start = useMutation({
    mutationFn: () =>
      api.startMemoryAnalysis(
        evidencePath,
        inventoryPath.trim() ? inventoryPath : null,
        outputPath.trim() ? outputPath : null,
      ),
    onSuccess: (job) => {
      setActionError(null);
      setCurrentJob(job);
      void client.invalidateQueries({ queryKey: ["jobs"] });
      void client.invalidateQueries({ queryKey: queryKeys.dashboard });
      void client.invalidateQueries({ queryKey: queryKeys.audit(6) });
    },
    onError: (error) => {
      setActionError(formatCommandError(error));
      setCurrentJob(null);
    },
  });

  const cancel = useMutation({
    mutationFn: (id: string) => api.cancelJob(id),
    onMutate: () => setCancelTarget(null),
    onSuccess: (job) => {
      setCurrentJob(job);
      void client.invalidateQueries({ queryKey: ["jobs"] });
      void client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
    onError: (error) => setActionError(formatCommandError(error)),
  });

  const live = currentJob ? byJob[currentJob.id] : undefined;
  const liveProgress = live?.progress ?? null;

  // A terminal event triggers a refresh of the persisted result.
  const terminal = live?.terminal === true;
  useEffect(() => {
    if (!terminal) return;
    void client.invalidateQueries({ queryKey: queryKeys.memory });
    void client.invalidateQueries({ queryKey: ["findings"] });
    void client.invalidateQueries({ queryKey: queryKeys.dashboard });
  }, [terminal, client]);

  const view = result.data;
  const summary = view?.summary;

  const columns: Array<DataColumn<FindingRecord>> = [
    { key: "severity", header: "Severity", render: (row) => <SeverityBadge severity={row.severity} /> },
    { key: "rule", header: "Rule", render: (row) => <span className="mono text-cyan">{row.rule_id}</span> },
    {
      key: "finding",
      header: "Finding",
      render: (row) => (
        <div className="max-w-[520px]">
          <div className="text-xs text-ink">{row.title}</div>
          <div className="truncate text-[11px] text-muted">{row.description}</div>
        </div>
      ),
    },
    { key: "confidence", header: "Confidence", render: (row) => <span className="mono text-xs text-ink">{row.confidence}%</span> },
    { key: "status", header: "Status", render: (row) => <StatusBadge status={row.status} /> },
  ];

  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <MetricCard
          label="Processes"
          value={summary ? `${summary.process_count}/${summary.scanned_process_count}` : "—"}
          hint="listed / scanned"
          tone="cyan"
          icon="≋"
        />
        <MetricCard
          label="Kernel modules"
          value={summary?.kernel_module_count ?? "—"}
          hint={summary ? `${summary.driver_count} drivers` : "no analysis"}
          tone="violet"
          icon="◇"
        />
        <MetricCard
          label="Network connections"
          value={summary?.network_connection_count ?? "—"}
          hint="synthetic evidence"
          tone="green"
          icon="⇄"
        />
        <MetricCard
          label="Review score"
          value={view?.overall_score ?? "—"}
          hint={view ? humanize(view.score_interpretation) : "run an analysis"}
          tone={view && view.overall_score >= 30 ? "red" : "amber"}
          icon="◉"
        />
      </div>

      <div className="grid gap-5 xl:grid-cols-3">
        <DashboardCard
          className="xl:col-span-2"
          title="Start analysis"
          subtitle="Analyses a bounded, synthetic evidence file in a background job. No live memory is acquired."
        >
          <form
            className="space-y-3"
            onSubmit={(event) => {
              event.preventDefault();
              start.mutate();
            }}
          >
            <label>
              <span className="label">Evidence JSON path (required)</span>
              <input
                className="input mono"
                value={evidencePath}
                onChange={(event) => setEvidencePath(event.target.value)}
                placeholder="crates\module-05-memory-forensics\data\sample_evidence.json"
                spellCheck={false}
              />
            </label>
            <div className="grid gap-3 sm:grid-cols-2">
              <label>
                <span className="label">Driver inventory (optional)</span>
                <input
                  className="input mono"
                  value={inventoryPath}
                  onChange={(event) => setInventoryPath(event.target.value)}
                  placeholder="reports\driver-inventory.json"
                  spellCheck={false}
                />
              </label>
              <label>
                <span className="label">Output report (optional, inside reports/)</span>
                <input
                  className="input mono"
                  value={outputPath}
                  onChange={(event) => setOutputPath(event.target.value)}
                  placeholder="memory-analysis.json"
                  spellCheck={false}
                />
              </label>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <button
                type="submit"
                className="btn btn-primary"
                disabled={!evidencePath.trim() || start.isPending}
              >
                {start.isPending ? "Queueing…" : "Start background analysis"}
              </button>
              <button
                type="button"
                className="btn btn-ghost"
                onClick={() => {
                  setEvidencePath("crates/module-05-memory-forensics/data/sample_evidence.json");
                  setInventoryPath("");
                  setOutputPath("");
                }}
              >
                Use sample evidence
              </button>
            </div>
          </form>

          {actionError ? (
            <div className="mt-3 rounded-lg border border-danger/30 bg-danger/5 p-3 text-xs text-danger">
              {actionError}
            </div>
          ) : null}

          <p className="mt-3 text-[11px] leading-relaxed text-muted">
            Findings are heuristic indicators for analyst review only. They do not prove compromise
            or malware. Cancellation is cooperative and stops between analysis stages.
          </p>
        </DashboardCard>

        <div className="space-y-5">
          {currentJob ? (
            <JobProgressPanel
              job={currentJob}
              live={liveProgress}
              canceling={cancel.isPending}
              onCancel={() => setCancelTarget(currentJob.id)}
            />
          ) : (
            <DashboardCard title="Job status" subtitle="No job started in this session">
              <EmptyState
                title="Idle"
                description="Start an analysis to watch queued, started, progress, finding, and completion events arrive live."
              />
            </DashboardCard>
          )}

          <DashboardCard title="Recent jobs" subtitle="Latest memory analysis attempts">
            {jobs.isLoading ? (
              <LoadingState label="Loading jobs…" />
            ) : jobs.error ? (
              <ErrorState error={jobs.error} onRetry={() => void jobs.refetch()} />
            ) : (jobs.data ?? []).length === 0 ? (
              <EmptyState title="No jobs yet" />
            ) : (
              <ul className="space-y-2">
                {(jobs.data ?? []).slice(0, 5).map((job) => (
                  <li
                    key={job.id}
                    className="flex items-center justify-between gap-2 rounded-lg border border-line bg-base/40 px-3 py-2"
                  >
                    <div className="min-w-0">
                      <div className="truncate text-xs text-ink">{humanize(job.kind)}</div>
                      <div className="text-[10px] text-muted">{formatTimestamp(job.created_at)}</div>
                    </div>
                    <StatusBadge status={job.state} />
                  </li>
                ))}
              </ul>
            )}
          </DashboardCard>
        </div>
      </div>

      <DashboardCard
        title="Analysis result"
        subtitle={
          view
            ? `Case ${view.case_id} · generated ${formatTimestamp(view.generated_at)}`
            : "No persisted memory analysis result"
        }
      >
        {result.isLoading ? (
          <LoadingState label="Loading result…" />
        ) : result.error ? (
          <ErrorState error={result.error} onRetry={() => void result.refetch()} />
        ) : !view ? (
          <EmptyState
            title="No result yet"
            description="Run an analysis against a synthetic evidence file to populate the result panel."
          />
        ) : (
          <div className="space-y-4">
            <div className="grid gap-2 text-[11px] text-muted sm:grid-cols-3">
              <div className="rounded-lg border border-line bg-base/50 p-3">
                <div className="uppercase tracking-wide">Evidence SHA-256</div>
                <div className="mono mt-1 break-all text-ink">{view.evidence_sha256 ?? "—"}</div>
              </div>
              <div className="rounded-lg border border-line bg-base/50 p-3">
                <div className="uppercase tracking-wide">Inventory SHA-256</div>
                <div className="mono mt-1 break-all text-ink">{view.driver_inventory_sha256 ?? "—"}</div>
              </div>
              <div className="rounded-lg border border-line bg-base/50 p-3">
                <div className="uppercase tracking-wide">Interpretation</div>
                <div className="mt-1 text-ink">{humanize(view.score_interpretation)}</div>
              </div>
            </div>

            <DataTable
              columns={columns}
              rows={view.findings}
              rowKey={(row) => row.id}
              dense
              emptyMessage="This evidence produced no findings."
            />
          </div>
        )}
      </DashboardCard>

      <ConfirmationDialog
        open={cancelTarget != null}
        title="Cancel analysis job?"
        description="The worker stops at the next cooperative checkpoint. Findings already produced stay available."
        confirmLabel="Cancel job"
        tone="danger"
        busy={cancel.isPending}
        onConfirm={() => {
          if (cancelTarget) cancel.mutate(cancelTarget);
        }}
        onCancel={() => setCancelTarget(null)}
      />
    </div>
  );
}
