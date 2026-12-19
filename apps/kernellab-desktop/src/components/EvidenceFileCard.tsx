import type { EvidenceMetadata } from "../types/models";
import { basename, formatBytes, formatTimestamp, shorten } from "../lib/ui";
import { StatusBadge } from "./StatusBadge";

export function EvidenceFileCard({
  evidence,
  selected = false,
  onSelect,
}: {
  evidence: EvidenceMetadata;
  selected?: boolean;
  onSelect?: (evidence: EvidenceMetadata) => void;
}) {
  return (
    <button
      type="button"
      onClick={onSelect ? () => onSelect(evidence) : undefined}
      className={[
        "w-full rounded-xl border p-4 text-left transition",
        selected
          ? "border-cyan/40 bg-cyan/5"
          : "border-line bg-panel hover:border-cyan/25 hover:bg-raised/40",
      ].join(" ")}
    >
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <div className="truncate text-sm font-semibold text-ink">{basename(evidence.source_file)}</div>
          <div className="mt-0.5 text-[11px] text-muted">{evidence.case_id}</div>
        </div>
        <StatusBadge status="valid" label="Hashed" />
      </div>

      <dl className="mt-3 grid grid-cols-2 gap-2 text-[11px] text-muted">
        <div>
          <dt className="uppercase tracking-wide">SHA-256</dt>
          <dd className="mono text-ink" title={evidence.sha256}>
            {shorten(evidence.sha256, 14, 8)}
          </dd>
        </div>
        <div>
          <dt className="uppercase tracking-wide">Size</dt>
          <dd className="text-ink">{formatBytes(evidence.size_bytes)}</dd>
        </div>
        <div>
          <dt className="uppercase tracking-wide">Imported</dt>
          <dd className="text-ink">{formatTimestamp(evidence.imported_at)}</dd>
        </div>
        <div>
          <dt className="uppercase tracking-wide">OS</dt>
          <dd className="truncate text-ink">{evidence.operating_system}</dd>
        </div>
      </dl>
    </button>
  );
}
