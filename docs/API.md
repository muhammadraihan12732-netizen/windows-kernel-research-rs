# KernelLab Desktop API

The desktop API is the Tauri command surface. The frontend calls it through
`invoke` (`src/services/tauri.ts`); no HTTP server or network socket is opened.

All arguments are passed as a single object. Rust `snake_case` parameters are
exposed in camelCase to JavaScript (Tauri's default rename rule), for example
`evidence_path` → `evidencePath`.

Every fallible command resolves to a typed error instead of a raw panic:

```json
{ "code": "invalid_input", "message": "evidence path must not be empty", "operation": null }
```

Codes come from `AppError` (`invalid_input`, `not_found`, `io`, `analysis`,
`serialization`, `unsupported`, `internal`) plus `storage`.

## IOCTL

| Command | Arguments | Returns |
|---|---|---|
| `decode_ioctl` | `raw: number` | `IoctlDecode` |
| `decode_ioctl_hex` | `input: string` | `IoctlDecode` |
| `encode_ioctl` | `deviceType: number`, `function: number`, `access: string`, `method: string` | `IoctlDecode` |
| `ioctl_findings` | `raw: number` | `FindingRecord[]` (preview, not persisted) |
| `analyze_ioctl` | `raw: number` | `FindingRecord[]` (persisted + audited) |

`IoctlDecode`:

```json
{
  "raw": 2147500035,
  "raw_hex": "0x80002003",
  "device_type": 32768,
  "function": 2048,
  "access": "FILE_ANY_ACCESS",
  "method": "METHOD_NEITHER"
}
```

## Driver inventory

| Command | Arguments | Returns |
|---|---|---|
| `collect_driver_inventory` | — | `DriverInventoryView` |
| `import_driver_inventory` | `path: string` | `DriverInventoryView` |
| `get_driver_inventory` | — | `DriverInventoryView \| null` |
| `get_driver_baseline` | — | `DriverInventoryView \| null` |
| `get_driver_baseline_diff` | — | `BaselineDiffSummary \| null` |
| `save_driver_baseline` | `path: string` | `DriverInventoryView` |
| `load_driver_baseline` | `path: string` | `DriverInventoryView` |
| `export_driver_inventory` | `path: string` | `string` (written path) |

Collection is read-only: it runs a fixed PowerShell CIM query against
`Win32_SystemDriver`, validates the JSON payload, and never loads, unloads, or
reconfigures a driver. Imported inventories are size-bounded (256 MiB) and
schema-checked.

## Driver integrity

| Command | Arguments | Returns |
|---|---|---|
| `enrich_driver_integrity` | `verifySignatures: boolean` | `DriverInventoryView` |
| `compare_driver_baseline` | — | `FindingRecord[]` |
| `analyze_driver_integrity` | `verifySignatures: boolean` | `FindingRecord[]` |

`enrich_driver_integrity` computes SHA-256 (and optionally Authenticode status)
through module-04 and replaces the in-memory current inventory. Comparison needs
a loaded baseline and returns `not_found` otherwise.

## Evidence

| Command | Arguments | Returns |
|---|---|---|
| `import_evidence` | `path: string`, `caseId: string` | `EvidenceMetadata` |
| `list_evidence` | — | `EvidenceMetadata[]` |
| `get_evidence` | `id: string` | `EvidenceMetadata \| null` |
| `evidence_count` | — | `number` |

Imports hash the file with SHA-256, deduplicate by hash, and never modify the
source. Empty case IDs and missing files are rejected.

## Memory forensics

| Command | Arguments | Returns |
|---|---|---|
| `get_memory_result` | — | `MemoryAnalysisView \| null` |
| `start_memory_analysis` | `evidencePath: string`, `inventoryPath?: string \| null`, `outputPath?: string \| null` | `JobRecord` |

`start_memory_analysis` returns as soon as the job is queued. Progress and
findings arrive as events.

## Jobs

| Command | Arguments | Returns |
|---|---|---|
| `list_jobs` | `limit?: number` (default 50) | `JobRecord[]` |
| `get_job` | `id: string` | `JobRecord \| null` |
| `cancel_job` | `id: string` | `JobRecord` |

Cancellation is cooperative: the worker stops at the next checkpoint, and
already-persisted findings remain available.

## Findings

| Command | Arguments | Returns |
|---|---|---|
| `list_findings` | `filter?: FindingFilter` | `FindingRecord[]` |
| `finding_counts` | — | `SeverityCounts` |
| `update_finding_status` | `id: string`, `status: FindingStatus` | `FindingRecord` |

`FindingFilter`:

```json
{
  "severity": "high | medium | low | info | critical | null",
  "source": "ioctl | driver_inventory | driver_integrity | memory_forensics | evidence | null",
  "status": "open | acknowledged | dismissed | resolved | null",
  "search": "string | null",
  "limit": 0
}
```

`limit: 0` means no limit.

## Reports

| Command | Arguments | Returns |
|---|---|---|
| `generate_report` | `caseId: string`, `format: "json" \| "html"`, `findings?: FindingRecord[] \| null` | `ReportRecord` |
| `list_reports` | — | `ReportRecord[]` |
| `get_report` | `id: string` | `ReportRecord \| null` |

Reports are written under the app-data reports directory, embed provenance
hashes (when available), and always include the analyst disclaimer. HTML output
escapes finding text before rendering.

## Settings and audit

| Command | Arguments | Returns |
|---|---|---|
| `get_settings` | — | `AppSettings` |
| `update_settings` | `settings: AppSettings` | `AppSettings` |
| `settings_path` | — | `string` |
| `list_audit_events` | `limit?: number` (default 100) | `AuditEvent[]` |

`AppSettings` defaults to `read_only: true`, `verify_signatures: true`, and a
256 MiB evidence cap. The backend rejects `read_only: false`.

## Dashboard

| Command | Arguments | Returns |
|---|---|---|
| `dashboard_snapshot` | — | `DashboardSnapshot` |

The snapshot combines finding counts, driver/evidence totals, job counts from
SQLite, the health banner, and the newest findings.

## Events

Seven events are emitted on the Tauri event bus with a versioned payload:

```
analysis:queued
analysis:started
analysis:progress
analysis:finding
analysis:completed
analysis:failed
analysis:cancelled
```

Payload:

```json
{
  "version": 1,
  "job_id": "uuid",
  "event": "analysis:progress",
  "state": "running",
  "progress": { "percent": 40, "stage": "correlating", "message": null },
  "message": null,
  "finding": null
}
```

`state`, `progress`, `message`, and `finding` are nullable depending on the
event. The frontend ignores payloads whose `version` is not `1`.
