import type { JobProgress, JobRecord } from "../types/models";
import { formatTimestamp, humanize, percent } from "../lib/ui";
import { StatusBadge } from "./StatusBadge";

export function JobProgressPanel({
  job,
  live,
  onCancel,
  canceling = false,
}: {
  job: JobRecord;
  live?: JobProgress | null;
  onCancel?: () => void;
  canceling?: boolean;
}) {
  const progress = live ?? job.progress;
  const value = percent(progress.percent);
  const cancellable = job.state === "queued" || job.state === "running";

  return (
    <div className="panel">
      <div className="panel-header">
        <div className="min-w-0">
          <h2 className="text-sm font-semibold text-ink">Analysis job</h2>
          <p className="truncate text-[11px] text-muted">{job.id}</p>
        </div>
        <div className="flex items-center gap-2">
          <StatusBadge status={job.state} />
          {cancellable && onCancel ? (
            <button
              type="button"
              className="btn btn-danger px-2.5 py-1 text-xs"
              onClick={onCancel}
              disabled={canceling}
            >
              {canceling ? "Cancelling…" : "Cancel"}
            </button>
          ) : null}
        </div>
      </div>

      <div className="space-y-3 p-4">
        <div>
          <div className="mb-1 flex items-center justify-between text-xs text-muted">
            <span>{humanize(progress.stage)}</span>
            <span className="font-mono text-ink">{value}%</span>
          </div>
          <div className="h-2 overflow-hidden rounded-full bg-base">
            <div
              className="h-full rounded-full bg-cyan transition-[width] duration-500"
              style={{ width: `${value}%` }}
            />
          </div>
        </div>

        {progress.message ? (
          <p className="text-xs leading-relaxed text-muted">{progress.message}</p>
        ) : null}

        <dl className="grid gap-2 text-[11px] text-muted sm:grid-cols-2">
          <div>
            <dt className="uppercase tracking-wide">Created</dt>
            <dd className="text-ink">{formatTimestamp(job.created_at)}</dd>
          </div>
          <div>
            <dt className="uppercase tracking-wide">Started</dt>
            <dd className="text-ink">{formatTimestamp(job.started_at)}</dd>
          </div>
          <div>
            <dt className="uppercase tracking-wide">Completed</dt>
            <dd className="text-ink">{formatTimestamp(job.completed_at)}</dd>
          </div>
          <div>
            <dt className="uppercase tracking-wide">Reference</dt>
            <dd className="truncate text-ink">{job.output_reference ?? "—"}</dd>
          </div>
        </dl>

        {job.error ? (
          <div className="rounded-lg border border-danger/30 bg-danger/5 p-3 text-xs text-danger">
            <span className="font-semibold">{job.error.code}:</span> {job.error.message}
          </div>
        ) : null}
      </div>
    </div>
  );
}
