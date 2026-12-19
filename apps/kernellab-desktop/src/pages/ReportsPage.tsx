import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { DashboardCard } from "../components/DashboardCard";
import { MetricCard } from "../components/MetricCard";
import { DataTable, type DataColumn } from "../components/DataTable";
import { SeverityBadge } from "../components/SeverityBadge";
import { StatusBadge } from "../components/StatusBadge";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { EmptyState } from "../components/EmptyState";
import { formatCommandError } from "../services/tauri";
import { formatTimestamp, humanize } from "../lib/ui";
import type { FindingRecord, ReportRecord } from "../types/models";

export function ReportsPage() {
  const client = useQueryClient();
  const [caseId, setCaseId] = useState("CASE-2026-001");
  const [format, setFormat] = useState<"json" | "html">("html");
  const [warning, setWarning] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(null);

  const reports = useQuery({ queryKey: queryKeys.reports, queryFn: api.reports });
  const findings = useQuery({
    queryKey: queryKeys.findings(null),
    queryFn: () => api.findings(null),
  });

  const generate = useMutation({
    mutationFn: () => api.generateReport(caseId, format),
    onSuccess: (report) => {
      setWarning(null);
      setSelectedId(report.id);
      setMessage(
        `Generated ${report.format.toUpperCase()} report for ${report.case_id} with ${report.findings.length} findings.`,
      );
      void client.invalidateQueries({ queryKey: queryKeys.reports });
      void client.invalidateQueries({ queryKey: ["audit"] });
      void client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
    onError: (error) => {
      setMessage(null);
      setWarning(formatCommandError(error));
    },
  });

  const rows = reports.data ?? [];
  const selected =
    rows.find((report) => report.id === selectedId) ?? rows[0] ?? null;

  const columns: Array<DataColumn<ReportRecord>> = [
    {
      key: "case",
      header: "Case",
      render: (row) => (
        <div>
          <div className="text-xs text-ink">{row.case_id}</div>
          <div className="mono text-[10px] text-muted">{row.id}</div>
        </div>
      ),
    },
    {
      key: "format",
      header: "Format",
      render: (row) => <span className="mono text-[11px] uppercase text-cyan">{row.format}</span>,
    },
    {
      key: "findings",
      header: "Findings",
      render: (row) => <span className="mono text-xs text-ink">{row.findings.length}</span>,
    },
    {
      key: "score",
      header: "Score",
      render: (row) => (
        <div>
          <div className="mono text-xs text-ink">{row.overall_score}</div>
          <div className="text-[10px] text-muted">{humanize(row.score_interpretation)}</div>
        </div>
      ),
    },
    {
      key: "generated",
      header: "Generated",
      render: (row) => <span className="text-[11px] text-muted">{formatTimestamp(row.generated_at)}</span>,
    },
  ];

  const findingColumns: Array<DataColumn<FindingRecord>> = [
    { key: "severity", header: "Severity", render: (row) => <SeverityBadge severity={row.severity} /> },
    { key: "rule", header: "Rule", render: (row) => <span className="mono text-cyan">{row.rule_id}</span> },
    { key: "title", header: "Finding", render: (row) => <span className="text-xs text-ink">{row.title}</span> },
    { key: "status", header: "Status", render: (row) => <StatusBadge status={row.status} /> },
  ];

  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <MetricCard label="Reports" value={rows.length} hint="generated locally" tone="cyan" icon="▥" />
        <MetricCard
          label="Findings available"
          value={findings.data?.length ?? "—"}
          hint="from the live registry"
          tone="violet"
          icon="◉"
        />
        <MetricCard
          label="Selected score"
          value={selected?.overall_score ?? "—"}
          hint={selected ? humanize(selected.score_interpretation) : "generate a report"}
          tone={selected && selected.overall_score >= 30 ? "red" : "amber"}
          icon="△"
        />
        <MetricCard
          label="Format"
          value={selected?.format.toUpperCase() ?? "—"}
          hint="deterministic export"
          tone="green"
          icon="◫"
        />
      </div>

      <DashboardCard
        title="Generate report"
        subtitle="Reports embed provenance hashes and the analyst disclaimer. Nothing is uploaded."
      >
        <form
          className="grid gap-3 sm:grid-cols-[1fr_180px_auto] sm:items-end"
          onSubmit={(event) => {
            event.preventDefault();
            generate.mutate();
          }}
        >
          <label>
            <span className="label">Case ID</span>
            <input
              className="input"
              value={caseId}
              onChange={(event) => setCaseId(event.target.value)}
              placeholder="CASE-2026-001"
            />
          </label>
          <label>
            <span className="label">Format</span>
            <select
              className="input"
              value={format}
              onChange={(event) => setFormat(event.target.value as "json" | "html")}
            >
              <option value="html">HTML</option>
              <option value="json">JSON</option>
            </select>
          </label>
          <button
            type="submit"
            className="btn btn-primary"
            disabled={generate.isPending || !caseId.trim()}
          >
            {generate.isPending ? "Generating…" : "Generate report"}
          </button>
        </form>

        {warning ? (
          <div className="mt-3 rounded-lg border border-danger/30 bg-danger/5 p-3 text-xs text-danger">
            {warning}
          </div>
        ) : null}
        {message ? (
          <div className="mt-3 rounded-lg border border-green/30 bg-green/5 p-3 text-xs text-green">
            {message}
          </div>
        ) : null}
      </DashboardCard>

      <div className="grid gap-5 xl:grid-cols-5">
        <DashboardCard className="xl:col-span-3" title="Report history" subtitle="Newest first">
          {reports.isLoading ? (
            <LoadingState label="Loading reports…" />
          ) : reports.error ? (
            <ErrorState error={reports.error} onRetry={() => void reports.refetch()} />
          ) : (
            <DataTable
              columns={columns}
              rows={rows}
              rowKey={(row) => row.id}
              selectedKey={selected?.id ?? null}
              onRowClick={(row) => setSelectedId(row.id)}
              dense
              emptyMessage="No reports yet. Generate one from the current findings."
            />
          )}
        </DashboardCard>

        <DashboardCard className="xl:col-span-2" title="Report preview" subtitle="Metadata and provenance">
          {!selected ? (
            <EmptyState title="No report selected" description="Generate a report to inspect its metadata stamp." />
          ) : (
            <div className="space-y-4">
              <div className="flex flex-wrap items-center gap-2">
                <StatusBadge status="completed" label={selected.format.toUpperCase()} />
                <span className="chip">Score {selected.overall_score}</span>
                <span className="chip">{humanize(selected.score_interpretation)}</span>
              </div>

              <dl className="space-y-2 text-[11px] text-muted">
                <div>
                  <dt className="uppercase tracking-wide">Case</dt>
                  <dd className="text-ink">{selected.case_id}</dd>
                </div>
                <div>
                  <dt className="uppercase tracking-wide">Generated</dt>
                  <dd className="text-ink">{formatTimestamp(selected.generated_at)}</dd>
                </div>
                <div>
                  <dt className="uppercase tracking-wide">Tool version</dt>
                  <dd className="text-ink">{selected.provenance.tool_version || "—"}</dd>
                </div>
                <div>
                  <dt className="uppercase tracking-wide">Evidence SHA-256</dt>
                  <dd className="mono break-all text-ink">{selected.provenance.evidence_sha256 ?? "—"}</dd>
                </div>
                <div>
                  <dt className="uppercase tracking-wide">Inventory SHA-256</dt>
                  <dd className="mono break-all text-ink">{selected.provenance.driver_inventory_sha256 ?? "—"}</dd>
                </div>
              </dl>

              <div className="rounded-lg border border-line bg-base/50 p-3 text-[11px] leading-relaxed text-muted">
                {selected.disclaimer}
              </div>
            </div>
          )}
        </DashboardCard>
      </div>

      <DashboardCard
        title="Findings in selected report"
        subtitle={selected ? `${selected.findings.length} records` : "No report selected"}
      >
        {!selected ? (
          <EmptyState title="Nothing to show" />
        ) : (
          <DataTable
            columns={findingColumns}
            rows={selected.findings}
            rowKey={(row) => row.id}
            dense
            emptyMessage="This report contains no findings."
          />
        )}
      </DashboardCard>
    </div>
  );
}
