import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { DashboardCard } from "../components/DashboardCard";
import { MetricCard } from "../components/MetricCard";
import { DataTable, type DataColumn } from "../components/DataTable";
import { SearchInput } from "../components/SearchInput";
import { SeverityBadge } from "../components/SeverityBadge";
import { StatusBadge } from "../components/StatusBadge";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { EmptyState } from "../components/EmptyState";
import { formatCommandError } from "../services/tauri";
import { formatTimestamp, shorten } from "../lib/ui";
import type { FindingRecord } from "../types/models";

export function DriverIntegrityPage() {
  const client = useQueryClient();
  const [verifySignatures, setVerifySignatures] = useState(true);
  const [warning, setWarning] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const [baselinePath, setBaselinePath] = useState("reports/driver-baseline.json");

  const inventory = useQuery({ queryKey: queryKeys.inventory, queryFn: api.inventory });
  const diff = useQuery({ queryKey: queryKeys.baselineDiff, queryFn: api.baselineDiff });

  const refresh = () => {
    void client.invalidateQueries({ queryKey: ["drivers"] });
    void client.invalidateQueries({ queryKey: queryKeys.dashboard });
    void client.invalidateQueries({ queryKey: ["findings"] });
    void client.invalidateQueries({ queryKey: ["audit"] });
  };

  const enrich = useMutation({
    mutationFn: () => api.enrichIntegrity(verifySignatures),
    onSuccess: (view) => {
      setWarning(null);
      const hashed = view.drivers.filter((driver) => driver.sha256).length;
      setMessage(`Enriched ${view.drivers.length} drivers (${hashed} hashed).`);
      refresh();
    },
    onError: (error) => {
      setMessage(null);
      setWarning(formatCommandError(error));
    },
  });

  const analyze = useMutation({
    mutationFn: () => api.analyzeIntegrity(verifySignatures),
    onSuccess: (findings) => {
      setWarning(null);
      setMessage(`Baseline comparison produced ${findings.length} findings.`);
      refresh();
    },
    onError: (error) => {
      setMessage(null);
      setWarning(formatCommandError(error));
    },
  });

  const compare = useMutation({
    mutationFn: api.compareBaseline,
    onSuccess: (findings) => {
      setWarning(null);
      setMessage(`Comparison finished with ${findings.length} findings.`);
      refresh();
    },
    onError: (error) => {
      setMessage(null);
      setWarning(formatCommandError(error));
    },
  });

  const saveBaseline = useMutation({
    mutationFn: () => api.saveBaseline(baselinePath),
    onSuccess: (view) => {
      setWarning(null);
      setMessage(`Baseline saved with ${view.drivers.length} drivers.`);
      refresh();
    },
    onError: (error) => {
      setMessage(null);
      setWarning(formatCommandError(error));
    },
  });

  const loadBaseline = useMutation({
    mutationFn: () => api.loadBaseline(baselinePath),
    onSuccess: (view) => {
      setWarning(null);
      setMessage(`Baseline loaded with ${view.drivers.length} drivers.`);
      refresh();
    },
    onError: (error) => {
      setMessage(null);
      setWarning(formatCommandError(error));
    },
  });

  const drivers = inventory.data?.drivers ?? [];
  const hashed = drivers.filter((driver) => driver.sha256).length;
  const signed = drivers.filter((driver) => driver.signature_status).length;
  const missing = drivers.filter((driver) => driver.image_exists === false);

  const findings = useQuery({
    queryKey: queryKeys.findings({ source: "driver_integrity" }),
    queryFn: () => api.findings({ source: "driver_integrity" }),
  });

  const filteredFindings = (findings.data ?? []).filter((finding) => {
    const term = search.trim().toLowerCase();
    if (!term) return true;
    return `${finding.rule_id} ${finding.title} ${finding.related_driver ?? ""}`
      .toLowerCase()
      .includes(term);
  });

  const columns: Array<DataColumn<FindingRecord>> = [
    { key: "severity", header: "Severity", render: (row) => <SeverityBadge severity={row.severity} /> },
    { key: "rule", header: "Rule", render: (row) => <span className="mono text-cyan">{row.rule_id}</span> },
    {
      key: "finding",
      header: "Finding",
      render: (row) => (
        <div className="max-w-[420px]">
          <div className="text-xs text-ink">{row.title}</div>
          <div className="mono truncate text-[11px] text-muted">{row.related_driver ?? "—"}</div>
        </div>
      ),
    },
    { key: "status", header: "Status", render: (row) => <StatusBadge status={row.status} /> },
  ];

  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <MetricCard label="Hashed" value={`${hashed}/${drivers.length}`} hint="SHA-256 coverage" tone="cyan" icon="#" />
        <MetricCard label="Signature status" value={`${signed}/${drivers.length}`} hint="presented by module-04" tone="green" icon="◇" />
        <MetricCard label="Missing images" value={missing.length} hint="path validation failures" tone="red" icon="!" />
        <MetricCard
          label="Baseline delta"
          value={diff.data ? `${diff.data.added + diff.data.changed + diff.data.removed}` : "—"}
          hint={diff.data ? `${diff.data.added} added · ${diff.data.removed} removed · ${diff.data.changed} changed` : "No baseline loaded"}
          tone="amber"
          icon="Δ"
        />
      </div>

      <DashboardCard
        title="Integrity workflow"
        subtitle="Hash and signature enrichment is read-only. Baseline comparison never mutates driver state."
      >
        <div className="grid gap-4 lg:grid-cols-3">
          <div className="space-y-3">
            <label className="flex items-center gap-2 text-xs text-muted">
              <input
                type="checkbox"
                checked={verifySignatures}
                onChange={(event) => setVerifySignatures(event.target.checked)}
                className="h-4 w-4 rounded border-line bg-base"
              />
              Verify Authenticode signatures (slower)
            </label>
            <button
              type="button"
              className="btn btn-primary w-full"
              onClick={() => enrich.mutate()}
              disabled={enrich.isPending || drivers.length === 0}
            >
              {enrich.isPending ? "Hashing images…" : "Enrich hashes and signatures"}
            </button>
            <button
              type="button"
              className="btn btn-muted w-full"
              onClick={() => analyze.mutate()}
              disabled={analyze.isPending || drivers.length === 0}
            >
              {analyze.isPending ? "Comparing…" : "Enrich and compare baseline"}
            </button>
            <button
              type="button"
              className="btn btn-ghost w-full"
              onClick={() => compare.mutate()}
              disabled={compare.isPending || drivers.length === 0}
            >
              {compare.isPending ? "Comparing…" : "Compare without re-hashing"}
            </button>
          </div>

          <div className="space-y-2">
            <label>
              <span className="label">Baseline file</span>
              <input
                className="input mono"
                value={baselinePath}
                onChange={(event) => setBaselinePath(event.target.value)}
              />
            </label>
            <div className="flex gap-2">
              <button
                type="button"
                className="btn btn-muted flex-1"
                onClick={() => saveBaseline.mutate()}
                disabled={saveBaseline.isPending || drivers.length === 0 || !baselinePath.trim()}
              >
                {saveBaseline.isPending ? "Saving…" : "Save baseline"}
              </button>
              <button
                type="button"
                className="btn btn-muted flex-1"
                onClick={() => loadBaseline.mutate()}
                disabled={loadBaseline.isPending || !baselinePath.trim()}
              >
                {loadBaseline.isPending ? "Loading…" : "Load baseline"}
              </button>
            </div>
          </div>

          <div className="rounded-lg border border-line bg-base/50 p-3 text-[11px] leading-relaxed text-muted">
            <div className="mb-1 text-[10px] font-semibold uppercase tracking-[0.14em] text-muted">
              Collection state
            </div>
            {inventory.data ? (
              <>
                <div className="text-ink">{inventory.data.host.computer_name}</div>
                <div>{inventory.data.host.os_caption}</div>
                <div className="mt-1">Collected {formatTimestamp(inventory.data.collected_at_utc)}</div>
                <div className="mt-1">{drivers.length} drivers in scope</div>
              </>
            ) : (
              <div>No inventory loaded. Collect or import one on the Driver Inventory page.</div>
            )}
          </div>
        </div>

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

      {missing.length > 0 ? (
        <DashboardCard title="Images not found on disk" subtitle="Path validation failures from the collector.">
          <DataTable
            columns={[
              { key: "name", header: "Driver", render: (row) => <span className="mono text-xs text-ink">{row.name}</span> },
              {
                key: "path",
                header: "Expected path",
                render: (row) => (
                  <span className="mono text-[11px] text-muted">{row.image_path ?? row.path_name ?? "—"}</span>
                ),
              },
              { key: "state", header: "State", render: (row) => <StatusBadge status={row.state} /> },
            ]}
            rows={missing}
            rowKey={(row) => row.name}
            dense
          />
        </DashboardCard>
      ) : null}

      <DashboardCard
        title="Integrity findings"
        subtitle="Baseline deviations and hash/signature observations."
        action={
          <div className="w-56">
            <SearchInput value={search} onChange={setSearch} placeholder="rule, driver, title" />
          </div>
        }
      >
        {findings.isLoading ? (
          <LoadingState label="Loading integrity findings…" />
        ) : findings.error ? (
          <ErrorState error={findings.error} onRetry={() => void findings.refetch()} />
        ) : filteredFindings.length === 0 ? (
          <EmptyState
            title="No integrity findings"
            description="Load a baseline and run a comparison to surface added, removed, changed, or unhashed drivers."
          />
        ) : (
          <DataTable
            columns={columns}
            rows={filteredFindings}
            rowKey={(row) => row.id}
            dense
            emptyMessage="No findings match the current search."
          />
        )}
      </DashboardCard>

      <p className="px-1 text-[11px] leading-relaxed text-muted">
        Reference hashes are truncated for display. Signature state is informational and does not
        assert trust. Missing images, hash drift, and unsigned drivers require analyst review.
        {inventory.data?.drivers[0]?.sha256
          ? ` Sample hash: ${shorten(inventory.data.drivers[0].sha256, 16, 8)}`
          : ""}
      </p>
    </div>
  );
}
