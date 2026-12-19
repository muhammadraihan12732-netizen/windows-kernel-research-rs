import { useMemo, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { DashboardCard } from "../components/DashboardCard";
import { FilterPanel } from "../components/FilterPanel";
import { SearchInput } from "../components/SearchInput";
import { DataTable, type DataColumn } from "../components/DataTable";
import { Pagination } from "../components/Pagination";
import { SeverityBadge } from "../components/SeverityBadge";
import { StatusBadge } from "../components/StatusBadge";
import { FindingDetailsPanel } from "../components/FindingDetailsPanel";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { formatCommandError } from "../services/tauri";
import { formatTimestamp, humanize } from "../lib/ui";
import type {
  FindingFilter,
  FindingRecord,
  FindingSource,
  FindingStatus,
  Severity,
} from "../types/models";

const SEVERITIES: Severity[] = ["critical", "high", "medium", "low", "info"];
const STATUSES: FindingStatus[] = ["open", "acknowledged", "dismissed", "resolved"];
const SOURCES: FindingSource[] = [
  "ioctl",
  "driver_inventory",
  "driver_integrity",
  "memory_forensics",
  "evidence",
];

const EMPTY_FILTER: FindingFilter = {
  severity: null,
  status: null,
  source: null,
  search: null,
};

export function FindingsExplorerPage() {
  const client = useQueryClient();
  const [filter, setFilter] = useState<FindingFilter>(EMPTY_FILTER);
  const [search, setSearch] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(25);
  const [warning, setWarning] = useState<string | null>(null);

  const findings = useQuery({
    queryKey: queryKeys.findings(filter),
    queryFn: () => api.findings(filter),
  });

  const counts = useQuery({ queryKey: queryKeys.findingCounts, queryFn: api.findingCounts });

  const updateStatus = useMutation({
    mutationFn: ({ id, status }: { id: string; status: FindingStatus }) =>
      api.updateFindingStatus(id, status),
    onSuccess: () => {
      setWarning(null);
      void client.invalidateQueries({ queryKey: ["findings"] });
      void client.invalidateQueries({ queryKey: queryKeys.dashboard });
      void client.invalidateQueries({ queryKey: ["audit"] });
    },
    onError: (error) => setWarning(formatCommandError(error)),
  });

  const rows = useMemo(() => {
    const term = search.trim().toLowerCase();
    const source = findings.data ?? [];
    if (!term) return source;
    return source.filter((finding) =>
      `${finding.rule_id} ${finding.title} ${finding.description} ${finding.related_driver ?? ""}`
        .toLowerCase()
        .includes(term),
    );
  }, [findings.data, search]);

  const pageRows = rows.slice((page - 1) * pageSize, page * pageSize);
  const selected = (findings.data ?? []).find((finding) => finding.id === selectedId) ?? null;

  const reset = () => {
    setFilter(EMPTY_FILTER);
    setSearch("");
    setPage(1);
  };

  const columns: Array<DataColumn<FindingRecord>> = [
    { key: "severity", header: "Severity", render: (row) => <SeverityBadge severity={row.severity} /> },
    { key: "rule", header: "Rule", render: (row) => <span className="mono text-cyan">{row.rule_id}</span> },
    {
      key: "title",
      header: "Finding",
      render: (row) => (
        <div className="max-w-[440px]">
          <div className="text-xs text-ink">{row.title}</div>
          <div className="text-[11px] text-muted">
            {humanize(row.source)} · {formatTimestamp(row.created_at)}
          </div>
        </div>
      ),
    },
    {
      key: "confidence",
      header: "Confidence",
      render: (row) => <span className="mono text-xs text-ink">{row.confidence}%</span>,
    },
    {
      key: "driver",
      header: "Driver / PID",
      render: (row) => (
        <span className="mono text-[11px] text-muted">
          {row.related_driver ?? (row.related_pid != null ? `pid ${row.related_pid}` : "—")}
        </span>
      ),
    },
    { key: "status", header: "Status", render: (row) => <StatusBadge status={row.status} /> },
  ];

  return (
    <div className="space-y-5">
      <FilterPanel onReset={reset}>
        <label>
          <span className="label">Severity</span>
          <select
            className="input"
            value={filter.severity ?? ""}
            onChange={(event) => {
              setFilter((current) => ({
                ...current,
                severity: (event.target.value || null) as Severity | null,
              }));
              setPage(1);
            }}
          >
            <option value="">All severities</option>
            {SEVERITIES.map((severity) => (
              <option key={severity} value={severity}>
                {humanize(severity)}
              </option>
            ))}
          </select>
        </label>

        <label>
          <span className="label">Status</span>
          <select
            className="input"
            value={filter.status ?? ""}
            onChange={(event) => {
              setFilter((current) => ({
                ...current,
                status: (event.target.value || null) as FindingStatus | null,
              }));
              setPage(1);
            }}
          >
            <option value="">All statuses</option>
            {STATUSES.map((status) => (
              <option key={status} value={status}>
                {humanize(status)}
              </option>
            ))}
          </select>
        </label>

        <label>
          <span className="label">Source</span>
          <select
            className="input"
            value={filter.source ?? ""}
            onChange={(event) => {
              setFilter((current) => ({
                ...current,
                source: (event.target.value || null) as FindingSource | null,
              }));
              setPage(1);
            }}
          >
            <option value="">All sources</option>
            {SOURCES.map((source) => (
              <option key={source} value={source}>
                {humanize(source)}
              </option>
            ))}
          </select>
        </label>

        <SearchInput
          value={search}
          onChange={(value) => {
            setSearch(value);
            setPage(1);
          }}
          label="Search"
          placeholder="rule, title, driver"
        />
      </FilterPanel>

      <div className="grid gap-5 xl:grid-cols-5">
        <DashboardCard
          className="xl:col-span-3"
          title="Findings"
          subtitle={
            counts.data
              ? `${counts.data.total} total · ${counts.data.critical} critical · ${counts.data.high} high`
              : "Filtered result set"
          }
          action={
            <button
              type="button"
              className="btn btn-ghost px-2.5 py-1 text-xs"
              onClick={() => void findings.refetch()}
              disabled={findings.isFetching}
            >
              {findings.isFetching ? "Refreshing…" : "Refresh"}
            </button>
          }
        >
          {warning ? (
            <div className="mb-3 rounded-lg border border-danger/30 bg-danger/5 p-3 text-xs text-danger">
              {warning}
            </div>
          ) : null}

          {findings.isLoading ? (
            <LoadingState label="Loading findings…" />
          ) : findings.error ? (
            <ErrorState error={findings.error} onRetry={() => void findings.refetch()} />
          ) : (
            <>
              <DataTable
                columns={columns}
                rows={pageRows}
                rowKey={(row) => row.id}
                selectedKey={selectedId}
                onRowClick={(row) => setSelectedId(row.id)}
                dense
                emptyMessage="No findings match the current filters."
              />
              <Pagination
                page={page}
                pageSize={pageSize}
                total={rows.length}
                onPageChange={setPage}
                onPageSizeChange={(size) => {
                  setPageSize(size);
                  setPage(1);
                }}
              />
            </>
          )}
        </DashboardCard>

        <div className="xl:col-span-2">
          <FindingDetailsPanel
            finding={selected}
            busy={updateStatus.isPending}
            onStatusChange={(status) => {
              if (!selected) return;
              updateStatus.mutate({ id: selected.id, status });
            }}
          />
        </div>
      </div>
    </div>
  );
}
