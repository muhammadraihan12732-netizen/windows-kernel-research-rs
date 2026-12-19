import { useEffect, useState } from "react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { DashboardCard } from "../components/DashboardCard";
import { MetricCard } from "../components/MetricCard";
import { StatusBadge } from "../components/StatusBadge";
import { LoadingState } from "../components/LoadingState";
import { ErrorState } from "../components/ErrorState";
import { formatCommandError } from "../services/tauri";
import { applyTheme } from "../lib/theme";
import { formatBytes } from "../lib/ui";
import type { AppSettings, Theme } from "../types/models";

const LOG_LEVELS = ["trace", "debug", "info", "warn", "error"];
const MB = 1024 * 1024;

export function SettingsPage() {
  const client = useQueryClient();
  const [draft, setDraft] = useState<AppSettings | null>(null);
  const [warning, setWarning] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  const settings = useQuery({ queryKey: queryKeys.settings, queryFn: api.settings });

  useEffect(() => {
    if (settings.data && !draft) {
      setDraft(settings.data);
    }
  }, [settings.data, draft]);

  const save = useMutation({
    mutationFn: (value: AppSettings) => api.updateSettings(value),
    onSuccess: (updated) => {
      setWarning(null);
      setDraft(updated);
      applyTheme(updated.theme);
      setMessage("Settings saved. Read-only guardrails remain enforced.");
      void client.invalidateQueries({ queryKey: queryKeys.settings });
      void client.invalidateQueries({ queryKey: ["audit"] });
    },
    onError: (error) => {
      setMessage(null);
      setWarning(formatCommandError(error));
    },
  });

  if (settings.isLoading) {
    return <LoadingState label="Loading settings…" />;
  }

  if (settings.error) {
    return <ErrorState error={settings.error} onRetry={() => void settings.refetch()} />;
  }

  if (!draft) {
    return <ErrorState error="Settings payload was empty." onRetry={() => void settings.refetch()} />;
  }

  const update = <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => {
    setDraft((current) => (current ? { ...current, [key]: value } : current));
  };

  const dirty = JSON.stringify(draft) !== JSON.stringify(settings.data);

  return (
    <div className="space-y-5">
      <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <MetricCard
          label="Mode"
          value={draft.read_only ? "Read-only" : "Write"}
          hint="enforced by the backend"
          tone={draft.read_only ? "green" : "red"}
          icon="◈"
        />
        <MetricCard
          label="Signature checks"
          value={draft.verify_signatures ? "Enabled" : "Disabled"}
          hint="Authenticode enrichment"
          tone={draft.verify_signatures ? "green" : "amber"}
          icon="◇"
        />
        <MetricCard label="Evidence limit" value={formatBytes(draft.max_evidence_bytes)} hint="per file" tone="cyan" icon="◫" />
        <MetricCard label="Log level" value={draft.log_level} hint="tracing filter" tone="violet" icon="≡" />
      </div>

      <div className="grid gap-5 xl:grid-cols-3">
        <DashboardCard
          className="xl:col-span-2"
          title="Application settings"
          subtitle="Changes are validated by the backend before they are persisted."
        >
          <form
            className="space-y-4"
            onSubmit={(event) => {
              event.preventDefault();
              save.mutate(draft);
            }}
          >
            <div className="grid gap-3 sm:grid-cols-2">
              <label>
                <span className="label">Theme</span>
                <select
                  className="input"
                  value={draft.theme}
                  onChange={(event) => update("theme", event.target.value as Theme)}
                >
                  <option value="dark">Dark</option>
                  <option value="light">Light</option>
                </select>
              </label>

              <label>
                <span className="label">Log level</span>
                <select
                  className="input"
                  value={draft.log_level}
                  onChange={(event) => update("log_level", event.target.value)}
                >
                  {LOG_LEVELS.map((level) => (
                    <option key={level} value={level}>
                      {level}
                    </option>
                  ))}
                </select>
              </label>

              <label>
                <span className="label">Maximum evidence size (MB)</span>
                <input
                  type="number"
                  min={1}
                  className="input mono"
                  value={Math.max(1, Math.round(draft.max_evidence_bytes / MB))}
                  onChange={(event) =>
                    update("max_evidence_bytes", Math.max(1, Number(event.target.value) || 1) * MB)
                  }
                />
              </label>

              <label>
                <span className="label">Database file name</span>
                <input
                  className="input mono"
                  value={draft.database_path}
                  onChange={(event) => update("database_path", event.target.value)}
                />
              </label>
            </div>

            <label className="flex items-start gap-2 rounded-lg border border-line bg-base/40 p-3">
              <input
                type="checkbox"
                checked={draft.verify_signatures}
                onChange={(event) => update("verify_signatures", event.target.checked)}
                className="mt-0.5 h-4 w-4 rounded border-line bg-base"
              />
              <span className="text-xs text-muted">
                <span className="block text-ink">Verify Authenticode signatures during enrichment</span>
                Slower on large inventories. Verification reads signed image metadata only.
              </span>
            </label>

            <label className="flex items-start gap-2 rounded-lg border border-line bg-base/30 p-3 opacity-80">
              <input
                type="checkbox"
                checked={draft.read_only}
                readOnly
                disabled
                className="mt-0.5 h-4 w-4 rounded border-line bg-base"
              />
              <span className="text-xs text-muted">
                <span className="block text-ink">Read-only analysis mode (locked)</span>
                This build refuses write mode. No driver load/unload, kernel memory access, or live
                IOCTL dispatch is available.
              </span>
            </label>

            {warning ? (
              <div className="rounded-lg border border-danger/30 bg-danger/5 p-3 text-xs text-danger">
                {warning}
              </div>
            ) : null}
            {message ? (
              <div className="rounded-lg border border-green/30 bg-green/5 p-3 text-xs text-green">
                {message}
              </div>
            ) : null}

            <div className="flex flex-wrap gap-2">
              <button type="submit" className="btn btn-primary" disabled={save.isPending || !dirty}>
                {save.isPending ? "Saving…" : "Save settings"}
              </button>
              <button
                type="button"
                className="btn btn-ghost"
                onClick={() => {
                  setDraft(settings.data ?? draft);
                  setWarning(null);
                  setMessage(null);
                }}
                disabled={!dirty || save.isPending}
              >
                Discard changes
              </button>
            </div>
          </form>
        </DashboardCard>

        <div className="space-y-5">
          <DashboardCard title="Guardrails" subtitle="Non-negotiable for this build">
            <ul className="space-y-2 text-xs text-muted">
              {[
                ["Driver load / unload", "blocked"],
                ["Kernel memory access", "blocked"],
                ["Live IOCTL dispatch", "blocked"],
                ["Persistence mechanisms", "blocked"],
                ["Shell execution", "blocked"],
                ["Evidence upload", "blocked"],
              ].map(([label, status]) => (
                <li
                  key={label}
                  className="flex items-center justify-between gap-2 rounded-lg border border-line bg-base/40 px-3 py-2"
                >
                  <span>{label}</span>
                  <StatusBadge status="rejected" label={status} />
                </li>
              ))}
            </ul>
          </DashboardCard>

          <DashboardCard title="Data locations" subtitle="Local only">
            <dl className="space-y-3 text-[11px] text-muted">
              <div>
                <dt className="uppercase tracking-wide">SQLite database</dt>
                <dd className="mono mt-1 break-all text-ink">{draft.database_path}</dd>
              </div>
              <div>
                <dt className="uppercase tracking-wide">Reports directory</dt>
                <dd className="mono mt-1 break-all text-ink">reports/</dd>
              </div>
              <div>
                <dt className="uppercase tracking-wide">Network access</dt>
                <dd className="mt-1 text-ink">None. All analysis is offline.</dd>
              </div>
            </dl>
          </DashboardCard>
        </div>
      </div>
    </div>
  );
}
