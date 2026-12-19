// Query keys and typed API helpers shared by pages.

import type {
  AppSettings,
  FindingFilter,
  FindingRecord,
  FindingStatus,
} from "../types/models";
import { invokeCommand } from "./tauri";

export const queryKeys = {
  dashboard: ["dashboard"] as const,
  findings: (filter?: FindingFilter | null) => ["findings", filter ?? null] as const,
  findingCounts: ["findings", "counts"] as const,
  inventory: ["drivers", "inventory"] as const,
  baseline: ["drivers", "baseline"] as const,
  baselineDiff: ["drivers", "diff"] as const,
  evidence: ["evidence"] as const,
  memory: ["memory", "result"] as const,
  jobs: (limit?: number) => ["jobs", limit ?? 50] as const,
  reports: ["reports"] as const,
  settings: ["settings"] as const,
  audit: (limit?: number) => ["audit", limit ?? 100] as const,
};

export const api = {
  dashboard: () => invokeCommand("dashboard_snapshot"),

  findings: (filter?: FindingFilter | null) =>
    invokeCommand("list_findings", { filter: filter ?? null }),
  findingCounts: () => invokeCommand("finding_counts"),
  updateFindingStatus: (id: string, status: FindingStatus) =>
    invokeCommand("update_finding_status", { id, status }),

  decodeIoctl: (raw: number) => invokeCommand("decode_ioctl", { raw }),
  decodeIoctlHex: (input: string) => invokeCommand("decode_ioctl_hex", { input }),
  encodeIoctl: (deviceType: number, fn: number, access: string, method: string) =>
    invokeCommand("encode_ioctl", { deviceType, function: fn, access, method }),
  ioctlFindings: (raw: number) => invokeCommand("ioctl_findings", { raw }),
  analyzeIoctl: (raw: number) => invokeCommand("analyze_ioctl", { raw }),

  inventory: () => invokeCommand("get_driver_inventory"),
  baseline: () => invokeCommand("get_driver_baseline"),
  baselineDiff: () => invokeCommand("get_driver_baseline_diff"),
  collectInventory: () => invokeCommand("collect_driver_inventory"),
  importInventory: (path: string) => invokeCommand("import_driver_inventory", { path }),
  saveBaseline: (path: string) => invokeCommand("save_driver_baseline", { path }),
  loadBaseline: (path: string) => invokeCommand("load_driver_baseline", { path }),
  exportInventory: (path: string) => invokeCommand("export_driver_inventory", { path }),
  enrichIntegrity: (verifySignatures: boolean) =>
    invokeCommand("enrich_driver_integrity", { verifySignatures }),
  compareBaseline: () => invokeCommand("compare_driver_baseline"),
  analyzeIntegrity: (verifySignatures: boolean) =>
    invokeCommand("analyze_driver_integrity", { verifySignatures }),

  evidence: () => invokeCommand("list_evidence"),
  getEvidence: (id: string) => invokeCommand("get_evidence", { id }),
  importEvidence: (path: string, caseId: string, notes?: string | null) =>
    invokeCommand("import_evidence", {
      path,
      caseId,
      notes: notes?.trim() ? notes.trim() : null,
    }),

  memoryResult: () => invokeCommand("get_memory_result"),
  startMemoryAnalysis: (
    evidencePath: string,
    inventoryPath?: string | null,
    outputPath?: string | null,
  ) =>
    invokeCommand("start_memory_analysis", {
      evidencePath,
      inventoryPath: inventoryPath ?? null,
      outputPath: outputPath ?? null,
    }),

  jobs: (limit = 50) => invokeCommand("list_jobs", { limit }),
  getJob: (id: string) => invokeCommand("get_job", { id }),
  cancelJob: (id: string) => invokeCommand("cancel_job", { id }),

  reports: () => invokeCommand("list_reports"),
  getReport: (id: string) => invokeCommand("get_report", { id }),
  generateReport: (caseId: string, format: "json" | "html", findings?: FindingRecord[]) =>
    invokeCommand("generate_report", { caseId, format, findings: findings ?? null }),

  settings: () => invokeCommand("get_settings"),
  updateSettings: (settings: AppSettings) =>
    invokeCommand("update_settings", { settings }),

  audit: (limit = 100) => invokeCommand("list_audit_events", { limit }),
};
