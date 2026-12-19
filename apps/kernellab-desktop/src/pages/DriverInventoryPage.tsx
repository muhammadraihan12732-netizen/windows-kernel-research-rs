import { useMemo, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { DashboardCard } from "../components/DashboardCard";
import { MetricCard } from "../components/MetricCard";
import { DataTable, type DataColumn } from "../components/DataTable";
import { SearchInput } from "../components/SearchInput";
import { Pagination } from "../components/Pagination";
import { StatusBadge } from "../components/StatusBadge";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { EmptyState } from "../components/EmptyState";
import { formatCommandError } from "../services/tauri";
import { formatTimestamp, humanize, shorten } from "../lib/ui";
import type { DriverView } from "../types/models";

export function DriverInventoryPage() {
  const client = useQueryClient();
  const [search, setSearch] = useState("");
  const [stateFilter, setStateFilter] = useState("all");
  const [onlyMissing, setOnlyMissing] = useState(false);
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(25);
  const [importPath, setImportPath] = useState("");
  const [exportPath, setExportPath] = useState("reports/driver-inventory.json");
  const [actionError, setActionError] = useState<string | null>(null);
  const [actionMessage, setActionMessage] = useState<string | null>(null);

  const inventory = useQuery({ queryKey: queryKeys.inventory, queryFn: api.inventory });

  const refresh = () => {
    void client.invalidateQueries({ queryKey: ["drivers"] });
    void client.invalidateQueries({ queryKey: queryKeys.dashboard });
    void client.invalidateQueries({ queryKey: ["audit"] });
  };

  const collect = useMutation({
    mutationFn: api.collectInventory,
    onSuccess: (view) => {
      setActionError(null);
      setActionMessage(`Collected ${view.drivers.length} drivers from ${view.host.computer_name}.`);
      refresh();
    },
    onError: (error) => setActionError(formatCommandError(error)),
  });

  const importInventory = useMutation({
    mutationFn: () => api.importInventory(importPath),
    onSuccess: (view) => {
      setActionError(null);
      setActionMessage(`Imported ${view.drivers.length} drivers from ${view.host.computer_name}.`);
      refresh();
    },
    onError: (error) => setActionError(formatCommandError(error)),
  });

  const exportInventory = useMutation({
    mutationFn: () => api.exportInventory(exportPath),
    onSuccess: (path) => {
      setActionError(null);
      setActionMessage(`Inventory exported to ${path}.`);
    },
    onError: (error) => setActionError(formatCommandError(error)),
  });

  const drivers = inventory.data?.drivers ?? [];
  const filtered = useMemo(() => {
    const term = search.trim().toLowerCase();
    return drivers.filter((driver) => {
      if (stateFilter !== "all" && driver.state.toLowerCase() !== stateFilter) return false;
      if (onlyMissing && driver.image_exists !== false) return false;
      if (!term) return true;
      return `${driver.name} ${driver.display_name} ${driver.image_path ?? ""} ${driver.sha256 ?? ""}`
        .toLowerCase()
        .includes(term);
    });
  }, [drivers, search, stateFilter, onlyMissing]);

  const pageRows = filtered.slice((page - 1) * pageSize, page * pageSize);

  const columns: Array<DataColumn<DriverView>> = [
    {
      key: "name",
      header: "Driver",
      render: (row) => (
        <div>
          <div className="font-medium text-ink">{row.display_name || row.name}</div>
          <div className="mono text-[11px] text-muted">{row.name}</div>
        </div>
      ),
    },
    {
      key: "state",
      header: "State",
      render: (row) => <StatusBadge status={row.state} />,
    },
    {
      key: "start",
      header: "Start",
      render: (row) => <span className="text-xs text-muted">{row.start_mode}</span>,
    },
    {
      key: "path",
      header: "Image path",
      render: (row) => (
        <div className="max-w-[320px]">
          <div className="mono truncate text-[11px] text-ink" title={row.path_name}>
            {row.image_path ?? (row.path_name || "—")}
          </div>
          <div className="mt-0.5 text-[10px] text-muted">
            {row.image_exists === true ? "present" : row.image_exists === false ? "missing" : "unknown"}
          </div>
        </div>
      ),
    },
    {
      key: "signature",
      header: "Signature",
      render: (row) =>
        row.signature_status ? (
          <StatusBadge
            status={row.signature_status.toLowerCase().includes("valid") ? "valid" : "warning"}
            label={row.signature_status}
          />
        ) : (
          <span className="text-[11px] text-muted">not verified</span>
        ),
    },
    {
      key: "hash",
      header: "SHA-256",
      render: (row) => (
        <span className="mono text-[11px] text-muted" title={row.sha256 ?? undefined}>
          {row.sha256 ? shorten(row.sha256, 10, 6) : "—"}
        </span>
      ),
    },
  ];

  const host = inventory.data?.host;

  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <MetricCard
          label="Drivers"
          value={drivers.length}
          hint={host ? `${host.computer_name} · ${host.os_caption}` : "No inventory loaded"}
          tone="cyan"
          icon="▤"
        />
        <MetricCard
          label="Running"
          value={drivers.filter((driver) => driver.state.toLowerCase() === "running").length}
          hint="service state"
          tone="green"
          icon="●"
        />
        <MetricCard
          label="Missing images"
          value={drivers.filter((driver) => driver.image_exists === false).length}
          hint="path did not resolve"
          tone="red"
          icon="!"
        />
        <MetricCard
          label="Unverified"
          value={drivers.filter((driver) => !driver.signature_status).length}
          hint="no signature status"
          tone="amber"
          icon="◇"
        />
      </div>

      <DashboardCard
        title="Collection and import"
        subtitle="CIM collection is read-only. Imported files are validated before use."
      >
        <div className="grid gap-4 lg:grid-cols-3">
          <div className="space-y-2">
            <button
              type="button"
              className="btn btn-primary w-full"
              onClick={() => collect.mutate()}
              disabled={collect.isPending}
            >
              {collect.isPending ? "Collecting…" : "Collect live inventory"}
            </button>
            <p className="text-[11px] leading-relaxed text-muted">
              Queries Win32_SystemDriver through PowerShell CIM. Does not load, unload, or modify any driver.
            </p>
          </div>

          <form
            className="space-y-2"
            onSubmit={(event) => {
              event.preventDefault();
              importInventory.mutate();
            }}
          >
            <label>
              <span className="label">Import inventory JSON</span>
              <input
                className="input mono"
                value={importPath}
                onChange={(event) => setImportPath(event.target.value)}
                placeholder="C:\\lab\\inventory.json"
              />
            </label>
            <button type="submit" className="btn btn-muted w-full" disabled={!importPath.trim() || importInventory.isPending}>
              {importInventory.isPending ? "Importing…" : "Import inventory"}
            </button>
          </form>

          <form
            className="space-y-2"
            onSubmit={(event) => {
              event.preventDefault();
              exportInventory.mutate();
            }}
          >
            <label>
              <span className="label">Export current inventory</span>
              <input
                className="input mono"
                value={exportPath}
                onChange={(event) => setExportPath(event.target.value)}
              />
            </label>
            <button type="submit" className="btn btn-muted w-full" disabled={!exportPath.trim() || exportInventory.isPending}>
              {exportInventory.isPending ? "Exporting…" : "Export JSON"}
            </button>
          </form>
        </div>

        {actionError ? (
          <div className="mt-3 rounded-lg border border-danger/30 bg-danger/5 p-3 text-xs text-danger">
            {actionError}
          </div>
        ) : null}
        {actionMessage ? (
          <div className="mt-3 rounded-lg border border-green/30 bg-green/5 p-3 text-xs text-green">
            {actionMessage}
          </div>
        ) : null}
      </DashboardCard>

      <DashboardCard
        title="Inventory"
        subtitle={
          inventory.data
            ? `Collected ${formatTimestamp(inventory.data.collected_at_utc)} · schema v${inventory.data.schema_version}`
            : "No inventory loaded"
        }
      >
        <div className="mb-4 grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
          <SearchInput value={search} onChange={(value) => { setSearch(value); setPage(1); }} label="Search drivers" placeholder="name, path, hash" />
          <label>
            <span className="label">Service state</span>
            <select
              className="input"
              value={stateFilter}
              onChange={(event) => { setStateFilter(event.target.value); setPage(1); }}
            >
              <option value="all">All states</option>
              <option value="running">Running</option>
              <option value="stopped">Stopped</option>
            </select>
          </label>
          <label className="flex items-end gap-2 pb-2 text-xs text-muted">
            <input
              type="checkbox"
              checked={onlyMissing}
              onChange={(event) => { setOnlyMissing(event.target.checked); setPage(1); }}
              className="h-4 w-4 rounded border-line bg-base"
            />
            Only missing images
          </label>
          <div className="flex items-end pb-2 text-xs text-muted">
            {humanize(stateFilter === "all" ? "all states" : stateFilter)} · {filtered.length} shown
          </div>
        </div>

        {inventory.isLoading ? (
          <LoadingState label="Loading inventory…" />
        ) : inventory.error ? (
          <ErrorState error={inventory.error} onRetry={() => void inventory.refetch()} />
        ) : drivers.length === 0 ? (
          <EmptyState
            title="No driver inventory yet"
            description="Collect the live inventory or import a JSON snapshot produced by driver-analyzer."
          />
        ) : (
          <>
            <DataTable
              columns={columns}
              rows={pageRows}
              rowKey={(row) => row.name}
              dense
              emptyMessage="No drivers match the current filters."
            />
            <Pagination
              page={page}
              pageSize={pageSize}
              total={filtered.length}
              onPageChange={setPage}
              onPageSizeChange={(size) => { setPageSize(size); setPage(1); }}
            />
          </>
        )}
      </DashboardCard>
    </div>
  );
}
