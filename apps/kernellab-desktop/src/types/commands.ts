import type {
  AppSettings,
  AuditEvent,
  BaselineDiffSummary,
  DashboardSnapshot,
  DriverInventoryView,
  EvidenceMetadata,
  FindingFilter,
  FindingRecord,
  IoctlDecode,
  JobRecord,
  MemoryAnalysisView,
  ReportFormat,
  ReportRecord,
  SeverityCounts,
} from "./models";

/** Command argument shapes. Names match Rust `#[tauri::command]` parameters. */
export interface MemoryAnalysisArgs {
  evidencePath: string;
  inventoryPath?: string | null;
  outputPath?: string | null;
}

export interface ReportGenerateArgs {
  caseId: string;
  format: ReportFormat;
  findings?: FindingRecord[];
}

/** Typed command map used by the client wrapper. */
export interface CommandMap {
  dashboard_snapshot: { args: undefined; result: DashboardSnapshot };
  decode_ioctl: { args: { raw: number }; result: IoctlDecode };
  decode_ioctl_hex: { args: { input: string }; result: IoctlDecode };
  encode_ioctl: {
    args: { deviceType: number; function: number; access: string; method: string };
    result: IoctlDecode;
  };
  ioctl_findings: { args: { raw: number }; result: FindingRecord[] };
  analyze_ioctl: { args: { raw: number }; result: FindingRecord[] };
  collect_driver_inventory: { args: undefined; result: DriverInventoryView };
  import_driver_inventory: { args: { path: string }; result: DriverInventoryView };
  get_driver_inventory: { args: undefined; result: DriverInventoryView | null };
  get_driver_baseline: { args: undefined; result: DriverInventoryView | null };
  get_driver_baseline_diff: { args: undefined; result: BaselineDiffSummary | null };
  save_driver_baseline: { args: { path: string }; result: DriverInventoryView };
  load_driver_baseline: { args: { path: string }; result: DriverInventoryView };
  export_driver_inventory: { args: { path: string }; result: string };
  enrich_driver_integrity: {
    args: { verifySignatures: boolean };
    result: DriverInventoryView;
  };
  compare_driver_baseline: { args: undefined; result: FindingRecord[] };
  analyze_driver_integrity: {
    args: { verifySignatures: boolean };
    result: FindingRecord[];
  };
  import_evidence: {
    args: { path: string; caseId: string; notes?: string | null };
    result: EvidenceMetadata;
  };
  list_evidence: { args: undefined; result: EvidenceMetadata[] };
  get_evidence: { args: { id: string }; result: EvidenceMetadata | null };
  evidence_count: { args: undefined; result: number };
  get_memory_result: { args: undefined; result: MemoryAnalysisView | null };
  start_memory_analysis: {
    args: {
      evidencePath: string;
      inventoryPath?: string | null;
      outputPath?: string | null;
    };
    result: JobRecord;
  };
  list_findings: { args: { filter?: FindingFilter | null }; result: FindingRecord[] };
  finding_counts: { args: undefined; result: SeverityCounts };
  update_finding_status: {
    args: { id: string; status: FindingRecord["status"] };
    result: FindingRecord;
  };
  generate_report: {
    args: { caseId: string; format: ReportFormat; findings?: FindingRecord[] | null };
    result: ReportRecord;
  };
  list_reports: { args: undefined; result: ReportRecord[] };
  get_report: { args: { id: string }; result: ReportRecord | null };
  list_jobs: { args: { limit?: number | null }; result: JobRecord[] };
  get_job: { args: { id: string }; result: JobRecord | null };
  cancel_job: { args: { id: string }; result: JobRecord };
  get_settings: { args: undefined; result: AppSettings };
  update_settings: { args: { settings: AppSettings }; result: AppSettings };
  settings_path: { args: undefined; result: string };
  list_audit_events: { args: { limit?: number | null }; result: AuditEvent[] };
}
