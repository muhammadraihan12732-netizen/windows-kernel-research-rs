// Browser-preview fixtures. These are only returned when the UI runs outside
// the Tauri runtime (for example `npm run dev` in a normal browser). The
// desktop app always uses the real Rust commands.

import type {
  AppSettings,
  AuditEvent,
  BaselineDiffSummary,
  DashboardSnapshot,
  DriverInventoryView,
  EvidenceMetadata,
  FindingRecord,
  IoctlDecode,
  JobRecord,
  MemoryAnalysisView,
  ReportRecord,
} from "../types/models";

const NOW = "2026-12-15T09:30:00Z";

export const demoFindings: FindingRecord[] = [
  {
    id: "9f8d0a51-0000-4000-8000-000000000001",
    job_id: null,
    rule_id: "MEM-001",
    title: "Process scan/list discrepancy",
    severity: "high",
    confidence: 65,
    description:
      "PID 4812 was found by the scanner but is missing from the primary process list.",
    evidence: ["PID: 4812", "scan source: synthetic"],
    recommendation:
      "Correlate acquisition time, process exit state, and related artifacts before concluding.",
    related_pid: 4812,
    related_driver: null,
    source: "memory_forensics",
    status: "open",
    created_at: "2026-12-15T09:12:00Z",
  },
  {
    id: "9f8d0a51-0000-4000-8000-000000000002",
    job_id: null,
    rule_id: "DRV-003",
    title: "Driver image path changed",
    severity: "medium",
    confidence: 60,
    description:
      "Synthetic driver path differs from the baseline path for demo_filter.sys.",
    evidence: ["baseline: C:\\Windows\\System32\\drivers\\demo_filter.sys"],
    recommendation: "Verify the signing chain and confirm the path change with the owner.",
    related_pid: null,
    related_driver: "demo_filter",
    source: "driver_integrity",
    status: "acknowledged",
    created_at: "2026-12-15T09:05:00Z",
  },
  {
    id: "9f8d0a51-0000-4000-8000-000000000003",
    job_id: null,
    rule_id: "RULE-IOCTL-001",
    title: "METHOD_NEITHER requires strict pointer validation",
    severity: "high",
    confidence: 50,
    description:
      "The decoded IOCTL uses caller-provided pointers. Decoding alone does not prove safety.",
    evidence: ["raw=0x80002003"],
    recommendation:
      "Review pointer probing, requestor mode, and buffer lifetime in the driver implementation.",
    related_pid: null,
    related_driver: null,
    source: "ioctl",
    status: "open",
    created_at: "2026-12-15T08:58:00Z",
  },
  {
    id: "9f8d0a51-0000-4000-8000-000000000004",
    job_id: null,
    rule_id: "MEM-004",
    title: "Driver image hash mismatch",
    severity: "high",
    confidence: 72,
    description:
      "A memory-resident driver hash differs from the supplied inventory hash.",
    evidence: ["driver: demo_filter", "inventory hash: 4a6c...", "memory hash: 91b0..."],
    recommendation: "Confirm the image source and re-acquire evidence if tampering is suspected.",
    related_pid: null,
    related_driver: "demo_filter",
    source: "memory_forensics",
    status: "open",
    created_at: "2026-12-15T08:41:00Z",
  },
  {
    id: "9f8d0a51-0000-4000-8000-000000000005",
    job_id: null,
    rule_id: "RULE-IOCTL-002",
    title: "IOCTL uses FILE_ANY_ACCESS",
    severity: "medium",
    confidence: 50,
    description:
      "The Access field does not require FILE_READ_ACCESS or FILE_WRITE_ACCESS.",
    evidence: ["raw=0x80002003"],
    recommendation: "Review the device ACL and dispatch authorization checks.",
    related_pid: null,
    related_driver: null,
    source: "ioctl",
    status: "open",
    created_at: "2026-12-15T08:30:00Z",
  },
  {
    id: "9f8d0a51-0000-4000-8000-000000000006",
    job_id: null,
    rule_id: "MEM-007",
    title: "Reviewed synthetic indicator",
    severity: "info",
    confidence: 40,
    description: "Synthetic informational finding retained for UI demonstration.",
    evidence: ["synthetic fixture"],
    recommendation: "No action required; kept for workflow demonstration.",
    related_pid: null,
    related_driver: null,
    source: "memory_forensics",
    status: "resolved",
    created_at: "2026-12-15T08:10:00Z",
  },
];

const demoInventory: DriverInventoryView = {
  schema_version: 1,
  collected_at_utc: "2026-12-15T09:00:00Z",
  host: {
    computer_name: "LAB-PC",
    os_caption: "Microsoft Windows 11 Pro",
    os_version: "10.0.26100",
    os_build: "26100",
    architecture: "64-bit",
  },
  drivers: [
    {
      name: "demo_filter",
      display_name: "KernelLab Demo Filter Driver",
      state: "Running",
      start_mode: "Manual",
      path_name: "\\SystemRoot\\System32\\drivers\\demo_filter.sys",
      image_path: "C:\\Windows\\System32\\drivers\\demo_filter.sys",
      image_exists: true,
      service_type: "Kernel Driver",
      started: true,
      start_name: "",
      error_control: "Normal",
      description: "Synthetic filter driver used by demo fixtures.",
      sha256: "4a6c2c1e4bd0a3e3f1bf1c4f77fa0f555ff7f8ef2c12f7e1e1ac9f0d2a3b4c5d",
      signature_status: "Valid",
      signer_subject: "CN=KernelLab Demo",
      signer_thumbprint: "DEMO0000000000000000000000000001",
    },
    {
      name: "disk",
      display_name: "Disk Driver",
      state: "Running",
      start_mode: "Boot",
      path_name: "\\SystemRoot\\System32\\drivers\\disk.sys",
      image_path: "C:\\Windows\\System32\\drivers\\disk.sys",
      image_exists: true,
      service_type: "Kernel Driver",
      started: true,
      start_name: "",
      error_control: "Normal",
      description: "Synthetic system driver entry.",
      sha256: "6c1b7a2d9e2f8a3b4c5d6e7f8091a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3",
      signature_status: "Valid",
      signer_subject: "CN=Microsoft Windows",
      signer_thumbprint: "DEMO0000000000000000000000000002",
    },
    {
      name: "tcpip",
      display_name: "TCP/IP Protocol Driver",
      state: "Running",
      start_mode: "System",
      path_name: "\\SystemRoot\\System32\\drivers\\tcpip.sys",
      image_path: "C:\\Windows\\System32\\drivers\\tcpip.sys",
      image_exists: true,
      service_type: "Kernel Driver",
      started: true,
      start_name: "",
      error_control: "Normal",
      description: "Synthetic network driver entry.",
      sha256: "8e2d4c6f8a0b1c3d5e7f9012a4b6c8d0e2f4a6b8c0d2e4f6809a1b3c5d7e9f01",
      signature_status: "Valid",
      signer_subject: "CN=Microsoft Windows",
      signer_thumbprint: "DEMO0000000000000000000000000003",
    },
    {
      name: "legacy_sensor",
      display_name: "Legacy Sensor",
      state: "Stopped",
      start_mode: "Disabled",
      path_name: "C:\\Program Files\\Legacy\\sensor.sys",
      image_path: "C:\\Program Files\\Legacy\\sensor.sys",
      image_exists: false,
      service_type: "Kernel Driver",
      started: false,
      start_name: "",
      error_control: "Normal",
      description: "Synthetic missing sample for integrity review.",
      sha256: null,
      signature_status: null,
      signer_subject: null,
      signer_thumbprint: null,
    },
  ],
};

const demoEvidence: EvidenceMetadata = {
  id: "6d0f3d1a-0000-4000-8000-000000000101",
  case_id: "CASE-2026-001",
  source_file: "crates/module-05-memory-forensics/data/sample_evidence.json",
  operating_system: "Windows 11 26100",
  acquisition_time: "2026-12-14T22:10:00Z",
  analysis_tool: "KernelLab synthetic fixture",
  analysis_version: "0.1.0",
  notes: "Synthetic dataset for UI preview.",
  sha256: "b1946ac92492d2347c6235b4d2611184c48f18f6c2b3f1a0b1e4b7f8e2a9c0d1",
  size_bytes: 4812,
  imported_at: "2026-12-15T09:08:00Z",
};

const demoJobs: JobRecord[] = [
  {
    id: "9b4f6f8a-0000-4000-8000-000000000201",
    kind: "memory_analysis",
    state: "completed",
    progress: { percent: 100, stage: "completed", message: null },
    cancellation_requested: false,
    request_summary: "sample_evidence.json",
    output_reference: "memory:CASE-2026-001",
    error: null,
    created_at: "2026-12-15T09:00:00Z",
    started_at: "2026-12-15T09:00:01Z",
    completed_at: "2026-12-15T09:00:04Z",
  },
  {
    id: "9b4f6f8a-0000-4000-8000-000000000202",
    kind: "driver_integrity",
    state: "completed",
    progress: { percent: 100, stage: "completed", message: null },
    cancellation_requested: false,
    request_summary: "baseline comparison",
    output_reference: null,
    error: null,
    created_at: "2026-12-15T08:50:00Z",
    started_at: "2026-12-15T08:50:01Z",
    completed_at: "2026-12-15T08:50:03Z",
  },
];

const demoMemory: MemoryAnalysisView = {
  case_id: "CASE-2026-001",
  generated_at: "2026-12-15T09:00:04Z",
  evidence_sha256: demoEvidence.sha256,
  driver_inventory_sha256: null,
  summary: {
    process_count: 42,
    scanned_process_count: 44,
    kernel_module_count: 118,
    driver_count: 4,
    network_connection_count: 27,
    finding_count: 3,
  },
  findings: demoFindings.filter((finding) => finding.source === "memory_forensics"),
  overall_score: 38,
  score_interpretation: "HIGH_REVIEW_PRIORITY",
};

const demoReport: ReportRecord = {
  id: "1a2b3c4d-0000-4000-8000-000000000301",
  job_id: null,
  case_id: "CASE-2026-001",
  format: "json",
  generated_at: "2026-12-15T09:20:00Z",
  overall_score: 38,
  score_interpretation: "HIGH_REVIEW_PRIORITY",
  findings: demoFindings.slice(0, 4),
  provenance: {
    tool_version: "0.1.0",
    evidence_sha256: demoEvidence.sha256,
    driver_inventory_sha256: null,
  },
  disclaimer:
    "Heuristic indicators for analyst review only. Not proof of compromise, malware, or vulnerability.",
};

const demoSettings: AppSettings = {
  theme: "dark",
  log_level: "info",
  max_evidence_bytes: 268435456,
  verify_signatures: true,
  read_only: true,
  database_path: "kernellab.sqlite",
};

const demoAudit: AuditEvent[] = [
  {
    id: "5c6d7e8f-0000-4000-8000-000000000401",
    event: "memory.analyze",
    actor: "local-analyst",
    detail: "case=CASE-2026-001; findings=3; score=38",
    created_at: "2026-12-15T09:00:04Z",
  },
  {
    id: "5c6d7e8f-0000-4000-8000-000000000402",
    event: "driver.integrity.compare",
    actor: "local-analyst",
    detail: "findings=4",
    created_at: "2026-12-15T08:50:03Z",
  },
  {
    id: "5c6d7e8f-0000-4000-8000-000000000403",
    event: "evidence.import",
    actor: "local-analyst",
    detail: "case=CASE-2026-001; sha256=b1946ac9...",
    created_at: "2026-12-15T08:40:00Z",
  },
];

const demoDiff: BaselineDiffSummary = {
  current_count: 4,
  baseline_count: 3,
  added: 1,
  removed: 0,
  changed: 1,
};

const demoDashboard: DashboardSnapshot = {
  total_findings: demoFindings.length,
  open_findings: demoFindings.filter((finding) => finding.status === "open").length,
  severity: {
    critical: 0,
    high: demoFindings.filter((finding) => finding.severity === "high").length,
    medium: demoFindings.filter((finding) => finding.severity === "medium").length,
    low: 0,
    info: demoFindings.filter((finding) => finding.severity === "info").length,
    total: demoFindings.length,
  },
  driver_count: demoInventory.drivers.length,
  evidence_count: 1,
  running_jobs: 0,
  completed_jobs: 2,
  failed_jobs: 0,
  recent_findings: demoFindings.slice(0, 5),
  health: {
    status: "ok",
    message: "Read-only analysis mode is active. Browser preview uses synthetic data.",
    read_only: true,
  },
  last_inventory_at: "2026-12-15T09:00:00Z",
  last_analysis_at: "2026-12-15T09:00:04Z",
};

const ACCESS_LABELS = ["FILE_ANY_ACCESS", "FILE_READ_ACCESS", "FILE_WRITE_ACCESS", "FILE_READ_WRITE"];
const METHOD_LABELS = ["METHOD_BUFFERED", "METHOD_IN_DIRECT", "METHOD_OUT_DIRECT", "METHOD_NEITHER"];

function decode(raw: number): IoctlDecode {
  const unsigned = raw >>> 0;
  return {
    raw: unsigned,
    raw_hex: `0x${unsigned.toString(16).toUpperCase().padStart(8, "0")}`,
    device_type: (unsigned >>> 16) & 0xffff,
    function: (unsigned >>> 2) & 0x0fff,
    access: ACCESS_LABELS[(unsigned >>> 14) & 0x3] ?? "FILE_ANY_ACCESS",
    method: METHOD_LABELS[unsigned & 0x3] ?? "METHOD_BUFFERED",
  };
}

function encode(deviceType: number, func: number, access: string, method: string): IoctlDecode {
  if (!Number.isInteger(deviceType) || deviceType < 0 || deviceType > 0xffff) {
    throw new Error("Device type must be an integer between 0 and 0xFFFF.");
  }
  if (!Number.isInteger(func) || func < 0 || func > 0x0fff) {
    throw new Error("Function must be an integer between 0 and 0xFFF.");
  }
  const accessBits = ACCESS_LABELS.indexOf(access.toUpperCase());
  if (accessBits < 0) {
    throw new Error(`unsupported access value: ${access}`);
  }
  const methodBits = METHOD_LABELS.indexOf(method.toUpperCase());
  if (methodBits < 0) {
    throw new Error(`unsupported transfer method: ${method}`);
  }
  const raw =
    (((deviceType & 0xffff) << 16) >>> 0) |
    ((accessBits & 0x3) << 14) |
    ((func & 0x0fff) << 2) |
    (methodBits & 0x3);
  return decode(raw);
}

function parseHex(input: string): number {
  const trimmed = input.trim();
  if (!/^(?:0x)?[0-9a-f]+$/i.test(trimmed)) {
    throw new Error(`invalid hexadecimal IOCTL code: ${input}`);
  }
  const raw = Number.parseInt(trimmed.replace(/^0x/i, ""), 16);
  if (!Number.isSafeInteger(raw) || raw < 0 || raw > 0xffffffff) {
    throw new Error(`invalid hexadecimal IOCTL code: ${input}`);
  }
  return raw;
}

/** Returns preview data for read-only commands, or `undefined`. */
export function demoResult(command: string, args?: Record<string, unknown>): unknown {
  switch (command) {
    case "dashboard_snapshot":
      return demoDashboard;
    case "list_findings": {
      const filter = (args?.filter ?? {}) as { severity?: string; status?: string; source?: string; search?: string; limit?: number };
      let items = [...demoFindings];
      if (filter.severity) items = items.filter((item) => item.severity === filter.severity);
      if (filter.status) items = items.filter((item) => item.status === filter.status);
      if (filter.source) items = items.filter((item) => item.source === filter.source);
      if (filter.search) {
        const term = filter.search.toLowerCase();
        items = items.filter((item) =>
          `${item.rule_id} ${item.title} ${item.description}`.toLowerCase().includes(term),
        );
      }
      return filter.limit ? items.slice(0, filter.limit) : items;
    }
    case "finding_counts":
      return demoDashboard.severity;
    case "get_driver_inventory":
      return demoInventory;
    case "get_driver_baseline":
      return demoInventory;
    case "get_driver_baseline_diff":
      return demoDiff;
    case "list_evidence":
      return [demoEvidence];
    case "evidence_count":
      return 1;
    case "get_evidence":
      return String(args?.id ?? "") === demoEvidence.id ? demoEvidence : null;
    case "get_memory_result":
      return demoMemory;
    case "list_reports":
      return [demoReport];
    case "get_report":
      return String(args?.id ?? "") === demoReport.id ? demoReport : null;
    case "list_jobs": {
      const limit = Number(args?.limit ?? 50);
      return limit > 0 ? demoJobs.slice(0, limit) : demoJobs;
    }
    case "get_job":
      return demoJobs.find((job) => job.id === String(args?.id ?? "")) ?? null;
    case "get_settings":
      return demoSettings;
    case "settings_path":
      return "browser-preview://kernellab-settings.json";
    case "list_audit_events":
      return demoAudit.slice(0, Number(args?.limit ?? 100));
    case "decode_ioctl":
      return decode(Number(args?.raw ?? 0x80002003));
    case "decode_ioctl_hex":
      return decode(parseHex(String(args?.input ?? "0x80002003")));
    case "encode_ioctl":
      return encode(
        Number(args?.deviceType ?? 0x8000),
        Number(args?.function ?? 0x800),
        String(args?.access ?? "FILE_ANY_ACCESS"),
        String(args?.method ?? "METHOD_NEITHER"),
      );
    case "ioctl_findings":
      return demoFindings.filter((finding) => finding.source === "ioctl");
    default:
      return undefined;
  }
}
