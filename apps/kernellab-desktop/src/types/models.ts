// Serializable contracts mirrored from `kernellab-contracts`.
// Keep field names snake_case: Rust serializes without renaming.

export type Severity = "info" | "low" | "medium" | "high" | "critical";

export type FindingStatus = "open" | "acknowledged" | "dismissed" | "resolved";

export type FindingSource =
  | "ioctl"
  | "driver_inventory"
  | "driver_integrity"
  | "memory_forensics"
  | "evidence";

export interface FindingRecord {
  id: string;
  job_id: string | null;
  rule_id: string;
  title: string;
  severity: Severity;
  confidence: number;
  description: string;
  evidence: string[];
  recommendation: string;
  related_pid: number | null;
  related_driver: string | null;
  source: FindingSource;
  status: FindingStatus;
  created_at: string;
}

export interface SeverityCounts {
  critical: number;
  high: number;
  medium: number;
  low: number;
  info: number;
  total: number;
}

export interface FindingFilter {
  severity?: Severity | null;
  source?: FindingSource | null;
  status?: FindingStatus | null;
  search?: string | null;
  limit?: number;
}

export interface HostView {
  computer_name: string;
  os_caption: string;
  os_version: string;
  os_build: string;
  architecture: string;
}

export interface DriverView {
  name: string;
  display_name: string;
  state: string;
  start_mode: string;
  path_name: string;
  image_path: string | null;
  image_exists: boolean | null;
  service_type: string;
  started: boolean | null;
  start_name: string;
  error_control: string;
  description: string;
  sha256: string | null;
  signature_status: string | null;
  signer_subject: string | null;
  signer_thumbprint: string | null;
}

export interface DriverInventoryView {
  schema_version: number;
  collected_at_utc: string;
  host: HostView;
  drivers: DriverView[];
}

export interface BaselineDiffSummary {
  current_count: number;
  baseline_count: number;
  added: number;
  removed: number;
  changed: number;
}

export type JobState = "queued" | "running" | "completed" | "failed" | "cancelled";

export type JobKind =
  | "driver_inventory"
  | "driver_integrity"
  | "memory_analysis"
  | "evidence_import"
  | "report_generation"
  | "ioctl_analysis";

export interface JobProgress {
  percent: number;
  stage: string;
  message: string | null;
}

export interface JobError {
  code: string;
  message: string;
}

export interface JobRecord {
  id: string;
  kind: JobKind;
  state: JobState;
  progress: JobProgress;
  cancellation_requested: boolean;
  request_summary: string | null;
  output_reference: string | null;
  error: JobError | null;
  created_at: string;
  started_at: string | null;
  completed_at: string | null;
}

export interface EvidenceMetadata {
  id: string;
  case_id: string;
  source_file: string;
  operating_system: string;
  acquisition_time: string | null;
  analysis_tool: string;
  analysis_version: string;
  notes: string | null;
  sha256: string;
  size_bytes: number;
  imported_at: string;
}

export interface EvidenceSummary {
  process_count: number;
  scanned_process_count: number;
  kernel_module_count: number;
  driver_count: number;
  network_connection_count: number;
  finding_count: number;
}

export interface MemoryAnalysisView {
  case_id: string;
  generated_at: string;
  evidence_sha256: string | null;
  driver_inventory_sha256: string | null;
  summary: EvidenceSummary;
  findings: FindingRecord[];
  overall_score: number;
  score_interpretation: string;
}

export type ReportFormat = "json" | "html";

export interface ReportProvenance {
  tool_version: string;
  evidence_sha256: string | null;
  driver_inventory_sha256: string | null;
}

export interface ReportRecord {
  id: string;
  job_id: string | null;
  case_id: string;
  format: ReportFormat;
  generated_at: string;
  overall_score: number;
  score_interpretation: string;
  findings: FindingRecord[];
  provenance: ReportProvenance;
  disclaimer: string;
}

export type Theme = "dark" | "light";

export interface AppSettings {
  theme: Theme;
  log_level: string;
  max_evidence_bytes: number;
  verify_signatures: boolean;
  read_only: boolean;
  database_path: string;
}

export interface SystemHealth {
  status: string;
  message: string;
  read_only: boolean;
}

export interface DashboardSnapshot {
  total_findings: number;
  open_findings: number;
  severity: SeverityCounts;
  driver_count: number;
  evidence_count: number;
  running_jobs: number;
  completed_jobs: number;
  failed_jobs: number;
  recent_findings: FindingRecord[];
  health: SystemHealth;
  last_inventory_at: string | null;
  last_analysis_at: string | null;
}

export interface AuditEvent {
  id: string;
  event: string;
  actor: string | null;
  detail: string | null;
  created_at: string;
}

export interface IoctlDecode {
  raw: number;
  raw_hex: string;
  device_type: number;
  function: number;
  access: string;
  method: string;
}

export interface CommandError {
  code: string;
  message: string;
  operation?: string;
}
