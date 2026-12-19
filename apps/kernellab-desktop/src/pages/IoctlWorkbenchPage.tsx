import { useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { DashboardCard } from "../components/DashboardCard";
import { DataTable, type DataColumn } from "../components/DataTable";
import { SeverityBadge } from "../components/SeverityBadge";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { EmptyState } from "../components/EmptyState";
import { formatCommandError } from "../services/tauri";
import type { FindingRecord } from "../types/models";

const ACCESS_OPTIONS = [
  "FILE_ANY_ACCESS",
  "FILE_READ_ACCESS",
  "FILE_WRITE_ACCESS",
  "FILE_READ_WRITE",
];

const METHOD_OPTIONS = [
  "METHOD_BUFFERED",
  "METHOD_IN_DIRECT",
  "METHOD_OUT_DIRECT",
  "METHOD_NEITHER",
];

function parseField(value: string, label: string, max: number): number {
  const trimmed = value.trim();
  if (!trimmed) {
    throw new Error(`${label} is required.`);
  }
  const isHex = /^0x/i.test(trimmed);
  const digits = isHex ? trimmed.slice(2) : trimmed;
  const valid = isHex ? /^[0-9a-f]+$/i.test(digits) : /^[0-9]+$/.test(digits);
  if (!valid) {
    throw new Error(`${label} must be a ${isHex ? "hexadecimal" : "decimal"} integer.`);
  }
  const parsed = Number.parseInt(digits, isHex ? 16 : 10);
  if (!Number.isSafeInteger(parsed) || parsed < 0 || parsed > max) {
    throw new Error(`${label} must be between 0 and 0x${max.toString(16).toUpperCase()}.`);
  }
  return parsed;
}

export function IoctlWorkbenchPage() {
  const client = useQueryClient();
  const [hexInput, setHexInput] = useState("0x80002003");
  const [submitted, setSubmitted] = useState("0x80002003");
  const [deviceType, setDeviceType] = useState("0x8000");
  const [functionCode, setFunctionCode] = useState("0x800");
  const [access, setAccess] = useState(ACCESS_OPTIONS[0]);
  const [method, setMethod] = useState(METHOD_OPTIONS[3]);
  const [actionError, setActionError] = useState<string | null>(null);
  const [actionMessage, setActionMessage] = useState<string | null>(null);

  const decoded = useQuery({
    queryKey: ["ioctl", "decode", submitted],
    queryFn: () => api.decodeIoctlHex(submitted),
    retry: false,
  });

  const raw = decoded.data?.raw;

  const findings = useQuery({
    queryKey: ["ioctl", "findings", raw],
    queryFn: () => api.ioctlFindings(raw ?? 0),
    enabled: typeof raw === "number",
  });

  const encode = useMutation({
    mutationFn: (input: {
      deviceType: number;
      functionCode: number;
      access: string;
      method: string;
    }) => api.encodeIoctl(input.deviceType, input.functionCode, input.access, input.method),
    onSuccess: (value) => {
      setActionError(null);
      setActionMessage(`Encoded ${value.raw_hex}.`);
      setHexInput(value.raw_hex);
      setSubmitted(value.raw_hex);
    },
    onError: (error) => {
      setActionMessage(null);
      setActionError(formatCommandError(error));
    },
  });

  const persist = useMutation({
    mutationFn: () => api.analyzeIoctl(raw ?? 0),
    onSuccess: (saved) => {
      setActionError(null);
      setActionMessage(
        saved.length > 0
          ? `Saved ${saved.length} design finding${saved.length === 1 ? "" : "s"} to the explorer.`
          : "No design findings to save for this IOCTL.",
      );
      void client.invalidateQueries({ queryKey: ["findings"] });
      void client.invalidateQueries({ queryKey: queryKeys.dashboard });
      void client.invalidateQueries({ queryKey: ["audit"] });
    },
    onError: (error) => {
      setActionMessage(null);
      setActionError(formatCommandError(error));
    },
  });

  const columns: Array<DataColumn<FindingRecord>> = [
    { key: "severity", header: "Severity", render: (row) => <SeverityBadge severity={row.severity} /> },
    { key: "rule", header: "Rule", render: (row) => <span className="mono text-cyan">{row.rule_id}</span> },
    { key: "title", header: "Finding", render: (row) => <span className="text-xs text-ink">{row.title}</span> },
  ];

  return (
    <div className="space-y-5">
      <div className="grid gap-5 xl:grid-cols-2">
        <DashboardCard
          title="Decode CTL_CODE"
          subtitle="Offline bit-field decoding. No device handle is opened."
        >
          <form
            className="flex flex-wrap items-end gap-3"
            onSubmit={(event) => {
              event.preventDefault();
              setActionError(null);
              setActionMessage(null);
              setSubmitted(hexInput.trim());
            }}
          >
            <label className="min-w-[220px] flex-1">
              <span className="label">IOCTL code (hex)</span>
              <input
                className="input mono"
                value={hexInput}
                onChange={(event) => setHexInput(event.target.value)}
                placeholder="0x80002003"
                spellCheck={false}
              />
            </label>
            <button type="submit" className="btn btn-primary">
              Decode
            </button>
          </form>

          {decoded.isLoading ? <div className="mt-4"><LoadingState label="Decoding…" /></div> : null}
          {decoded.error ? (
            <div className="mt-4">
              <ErrorState error={decoded.error} onRetry={() => void decoded.refetch()} />
            </div>
          ) : null}

          {decoded.data ? (
            <dl className="mt-4 grid grid-cols-2 gap-3 text-xs sm:grid-cols-3">
              {[
                ["Raw", decoded.data.raw_hex],
                ["Device type", `0x${decoded.data.device_type.toString(16).toUpperCase().padStart(4, "0")}`],
                ["Function", `0x${decoded.data.function.toString(16).toUpperCase().padStart(3, "0")}`],
                ["Access", decoded.data.access],
                ["Method", decoded.data.method],
                ["Schema", "CTL_CODE 32-bit"],
              ].map(([label, value]) => (
                <div key={label} className="rounded-lg border border-line bg-base/50 p-3">
                  <dt className="text-[10px] uppercase tracking-[0.12em] text-muted">{label}</dt>
                  <dd className="mono mt-1 break-words text-cyan">{value}</dd>
                </div>
              ))}
            </dl>
          ) : null}
        </DashboardCard>

        <DashboardCard
          title="Encode fields"
          subtitle="Build a CTL_CODE from vendor-defined fields."
        >
          <form
            className="space-y-3"
            onSubmit={(event) => {
              event.preventDefault();
              try {
                const device = parseField(deviceType, "Device type", 0xffff);
                const func = parseField(functionCode, "Function", 0x0fff);
                setActionError(null);
                setActionMessage(null);
                encode.mutate({ deviceType: device, functionCode: func, access, method });
              } catch (error) {
                setActionMessage(null);
                setActionError(error instanceof Error ? error.message : String(error));
              }
            }}
          >
            <div className="grid gap-3 sm:grid-cols-2">
              <label>
                <span className="label">Device type (16-bit)</span>
                <input
                  className="input mono"
                  value={deviceType}
                  onChange={(event) => setDeviceType(event.target.value)}
                  placeholder="0x8000"
                  spellCheck={false}
                />
                <span className="mt-1 block text-[10px] text-muted">Decimal or 0x hex, 0–0xFFFF</span>
              </label>
              <label>
                <span className="label">Function (12-bit)</span>
                <input
                  className="input mono"
                  value={functionCode}
                  onChange={(event) => setFunctionCode(event.target.value)}
                  placeholder="0x800"
                  spellCheck={false}
                />
                <span className="mt-1 block text-[10px] text-muted">Decimal or 0x hex, 0–0xFFF</span>
              </label>
              <label>
                <span className="label">Access</span>
                <select className="input" value={access} onChange={(event) => setAccess(event.target.value)}>
                  {ACCESS_OPTIONS.map((option) => (
                    <option key={option} value={option}>{option}</option>
                  ))}
                </select>
              </label>
              <label>
                <span className="label">Transfer method</span>
                <select className="input" value={method} onChange={(event) => setMethod(event.target.value)}>
                  {METHOD_OPTIONS.map((option) => (
                    <option key={option} value={option}>{option}</option>
                  ))}
                </select>
              </label>
            </div>
            <button type="submit" className="btn btn-primary" disabled={encode.isPending}>
              {encode.isPending ? "Encoding…" : "Encode"}
            </button>
          </form>
        </DashboardCard>
      </div>

      {actionError ? (
        <div
          role="alert"
          className="rounded-lg border border-danger/30 bg-danger/5 p-3 text-xs text-danger"
        >
          {actionError}
        </div>
      ) : null}
      {actionMessage ? (
        <div
          role="status"
          className="rounded-lg border border-green/30 bg-green/5 p-3 text-xs text-green"
        >
          {actionMessage}
        </div>
      ) : null}

      <DashboardCard
        title="Design findings"
        subtitle="Static field review only; not proof of vulnerability."
        action={
          <button
            type="button"
            className="btn btn-primary px-2.5 py-1 text-xs"
            onClick={() => persist.mutate()}
            disabled={typeof raw !== "number" || persist.isPending}
          >
            {persist.isPending ? "Saving…" : "Save findings"}
          </button>
        }
      >
        {typeof raw !== "number" ? (
          <EmptyState title="Decode a code first" description="Design findings are generated from the decoded raw value." />
        ) : findings.isLoading ? (
          <LoadingState label="Reviewing fields…" />
        ) : findings.error ? (
          <ErrorState error={findings.error} onRetry={() => void findings.refetch()} />
        ) : (
          <DataTable
            columns={columns}
            rows={findings.data ?? []}
            rowKey={(row) => row.id}
            dense
            emptyMessage="No design findings for this IOCTL."
          />
        )}
      </DashboardCard>
    </div>
  );
}
