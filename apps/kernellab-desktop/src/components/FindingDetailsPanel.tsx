import type { FindingRecord, FindingStatus } from "../types/models";
import { formatTimestamp, humanize } from "../lib/ui";
import { SeverityBadge } from "./SeverityBadge";
import { StatusBadge } from "./StatusBadge";
import { EmptyState } from "./EmptyState";

const STATUSES: FindingStatus[] = ["open", "acknowledged", "dismissed", "resolved"];

export function FindingDetailsPanel({
  finding,
  onStatusChange,
  busy = false,
}: {
  finding: FindingRecord | null;
  onStatusChange?: (status: FindingStatus) => void;
  busy?: boolean;
}) {
  if (!finding) {
    return (
      <div className="panel">
        <div className="panel-header">
          <h2 className="text-sm font-semibold text-ink">Finding details</h2>
        </div>
        <EmptyState
          title="Select a finding"
          description="Choose a row in the explorer to review evidence, confidence, and analyst workflow actions."
        />
      </div>
    );
  }

  return (
    <div className="panel">
      <div className="panel-header">
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <SeverityBadge severity={finding.severity} />
            <StatusBadge status={finding.status} />
          </div>
          <h2 className="mt-2 text-sm font-semibold text-ink">{finding.title}</h2>
        </div>
      </div>

      <div className="space-y-4 p-4">
        <dl className="grid grid-cols-2 gap-3 text-[11px] text-muted">
          <div>
            <dt className="uppercase tracking-wide">Rule</dt>
            <dd className="mono text-ink">{finding.rule_id}</dd>
          </div>
          <div>
            <dt className="uppercase tracking-wide">Source</dt>
            <dd className="text-ink">{humanize(finding.source)}</dd>
          </div>
          <div>
            <dt className="uppercase tracking-wide">Created</dt>
            <dd className="text-ink">{formatTimestamp(finding.created_at)}</dd>
          </div>
          <div>
            <dt className="uppercase tracking-wide">Related driver</dt>
            <dd className="truncate text-ink">{finding.related_driver ?? "—"}</dd>
          </div>
          <div>
            <dt className="uppercase tracking-wide">Related PID</dt>
            <dd className="text-ink">{finding.related_pid ?? "—"}</dd>
          </div>
          <div>
            <dt className="uppercase tracking-wide">Confidence</dt>
            <dd className="text-ink">{finding.confidence}%</dd>
          </div>
        </dl>

        <div className="h-1.5 overflow-hidden rounded-full bg-base">
          <div
            className="h-full rounded-full bg-cyan"
            style={{ width: `${Math.max(0, Math.min(100, finding.confidence))}%` }}
          />
        </div>

        <section>
          <h3 className="section-title">Description</h3>
          <p className="mt-1 text-xs leading-relaxed text-muted">{finding.description}</p>
        </section>

        <section>
          <h3 className="section-title">Evidence</h3>
          {finding.evidence.length === 0 ? (
            <p className="mt-1 text-xs text-muted">No evidence strings recorded.</p>
          ) : (
            <ul className="mt-1 space-y-1">
              {finding.evidence.map((item, index) => (
                <li key={`${finding.id}-${index}`} className="mono break-words text-muted">
                  <span className="text-cyan">›</span> {item}
                </li>
              ))}
            </ul>
          )}
        </section>

        <section>
          <h3 className="section-title">Recommendation</h3>
          <p className="mt-1 text-xs leading-relaxed text-muted">{finding.recommendation}</p>
        </section>

        {onStatusChange ? (
          <section>
            <h3 className="section-title">Analyst workflow</h3>
            <div className="mt-2 flex flex-wrap gap-2">
              {STATUSES.map((status) => (
                <button
                  key={status}
                  type="button"
                  className={status === finding.status ? "btn btn-primary px-2.5 py-1 text-xs" : "btn btn-ghost px-2.5 py-1 text-xs"}
                  onClick={() => onStatusChange(status)}
                  disabled={busy || status === finding.status}
                >
                  {humanize(status)}
                </button>
              ))}
            </div>
          </section>
        ) : null}
      </div>
    </div>
  );
}
