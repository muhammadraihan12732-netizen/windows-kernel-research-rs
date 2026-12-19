import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { DashboardCard } from "../components/DashboardCard";
import { MetricCard } from "../components/MetricCard";
import { EvidenceFileCard } from "../components/EvidenceFileCard";
import { StatusBadge } from "../components/StatusBadge";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { EmptyState } from "../components/EmptyState";
import { formatCommandError } from "../services/tauri";
import { basename, formatBytes, formatTimestamp } from "../lib/ui";
import type { EvidenceMetadata } from "../types/models";

export function EvidenceManagerPage() {
  const client = useQueryClient();
  const [path, setPath] = useState(
    "crates/module-05-memory-forensics/data/sample_evidence.json",
  );
  const [caseId, setCaseId] = useState("CASE-2026-001");
  const [notes, setNotes] = useState("");
  const [warning, setWarning] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [imported, setImported] = useState<EvidenceMetadata | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(null);

  const evidence = useQuery({ queryKey: queryKeys.evidence, queryFn: api.evidence });

  const importEvidence = useMutation({
    mutationFn: () => api.importEvidence(path, caseId, notes),
    onSuccess: (metadata) => {
      setWarning(null);
      setImported(metadata);
      setSelectedId(metadata.id);
      setMessage(
        `Imported ${basename(metadata.source_file)} (${formatBytes(metadata.size_bytes)}).`,
      );
      void client.invalidateQueries({ queryKey: queryKeys.evidence });
      void client.invalidateQueries({ queryKey: queryKeys.dashboard });
      void client.invalidateQueries({ queryKey: ["audit"] });
    },
    onError: (error) => {
      setMessage(null);
      setWarning(formatCommandError(error));
    },
  });

  const items = evidence.data ?? [];
  const selected = items.find((item) => item.id === selectedId) ?? imported;
  const totalBytes = items.reduce((sum, item) => sum + item.size_bytes, 0);

  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <MetricCard label="Evidence files" value={items.length} hint="hash-verified imports" tone="cyan" icon="▣" />
        <MetricCard label="Total size" value={formatBytes(totalBytes)} hint="bounded by settings" tone="violet" icon="◫" />
        <MetricCard
          label="Cases"
          value={new Set(items.map((item) => item.case_id)).size}
          hint="distinct case IDs"
          tone="green"
          icon="◈"
        />
        <MetricCard
          label="Selected"
          value={selected ? basename(selected.source_file) : "—"}
          hint={selected ? formatTimestamp(selected.imported_at) : "choose a file"}
          tone="amber"
          icon="▤"
        />
      </div>

      <div className="grid gap-5 xl:grid-cols-3">
        <DashboardCard
          className="xl:col-span-2"
          title="Import evidence"
          subtitle="Files are hashed with SHA-256 and size-checked before any analysis runs."
        >
          <form
            className="space-y-3"
            onSubmit={(event) => {
              event.preventDefault();
              importEvidence.mutate();
            }}
          >
            <label>
              <span className="label">Evidence file path</span>
              <input
                className="input mono"
                value={path}
                onChange={(event) => setPath(event.target.value)}
                placeholder="C:\lab\sample_evidence.json"
                spellCheck={false}
              />
            </label>
            <div className="grid gap-3 sm:grid-cols-2">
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
                <span className="label">Notes (optional)</span>
                <input
                  className="input"
                  value={notes}
                  onChange={(event) => setNotes(event.target.value)}
                  placeholder="Acquisition context"
                />
              </label>
            </div>
            <button
              type="submit"
              className="btn btn-primary"
              disabled={importEvidence.isPending || !path.trim() || !caseId.trim()}
            >
              {importEvidence.isPending ? "Hashing…" : "Import and hash"}
            </button>
            <p className="text-[11px] leading-relaxed text-muted">
              {notes.trim()
                ? "Notes are stored with the imported metadata in the local database; the evidence file is never modified."
                : "Evidence files are never modified. Import copies metadata only; the source stays untouched."}
            </p>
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

        <DashboardCard title="Selected evidence" subtitle="Integrity metadata">
          {!selected ? (
            <EmptyState title="Nothing selected" description="Choose an evidence card to review its hash and provenance." />
          ) : (
            <dl className="space-y-3 text-[11px] text-muted">
              <div>
                <dt className="uppercase tracking-wide">Source</dt>
                <dd className="mono mt-1 break-all text-ink">{selected.source_file}</dd>
              </div>
              <div>
                <dt className="uppercase tracking-wide">Case</dt>
                <dd className="mt-1 text-ink">{selected.case_id}</dd>
              </div>
              <div>
                <dt className="uppercase tracking-wide">SHA-256</dt>
                <dd className="mono mt-1 break-all text-ink">{selected.sha256}</dd>
              </div>
              <div className="grid grid-cols-2 gap-2">
                <div>
                  <dt className="uppercase tracking-wide">Size</dt>
                  <dd className="mt-1 text-ink">{formatBytes(selected.size_bytes)}</dd>
                </div>
                <div>
                  <dt className="uppercase tracking-wide">Imported</dt>
                  <dd className="mt-1 text-ink">{formatTimestamp(selected.imported_at)}</dd>
                </div>
                <div>
                  <dt className="uppercase tracking-wide">Operating system</dt>
                  <dd className="mt-1 text-ink">{selected.operating_system || "—"}</dd>
                </div>
                <div>
                  <dt className="uppercase tracking-wide">Tool</dt>
                  <dd className="mt-1 text-ink">
                    {selected.analysis_tool} {selected.analysis_version}
                  </dd>
                </div>
              </div>
              {selected.notes ? (
                <div>
                  <dt className="uppercase tracking-wide">Notes</dt>
                  <dd className="mt-1 text-ink">{selected.notes}</dd>
                </div>
              ) : null}
            </dl>
          )}
        </DashboardCard>
      </div>

      <DashboardCard
        title="Evidence library"
        subtitle={`${items.length} imported file${items.length === 1 ? "" : "s"}`}
        action={<StatusBadge status="valid" label="Read-only" />}
      >
        {evidence.isLoading ? (
          <LoadingState label="Loading evidence…" />
        ) : evidence.error ? (
          <ErrorState error={evidence.error} onRetry={() => void evidence.refetch()} />
        ) : items.length === 0 ? (
          <EmptyState
            title="No evidence imported"
            description="Import a synthetic evidence file to populate the library. The sample fixture lives in module-05."
          />
        ) : (
          <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
            {items.map((item) => (
              <EvidenceFileCard
                key={item.id}
                evidence={item}
                selected={selected?.id === item.id}
                onSelect={(value) => setSelectedId(value.id)}
              />
            ))}
          </div>
        )}
      </DashboardCard>
    </div>
  );
}
