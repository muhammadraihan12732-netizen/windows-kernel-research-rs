# KernelLab Desktop Architecture

## Scope

The desktop platform is an additive layer beside the original workspace. It keeps
the seven existing crates, `gui/`, `lab-backend`, and all fixtures. No existing
public API was renamed or removed. The only replaced file is
`crates/driver-analyzer/src/collector.rs`, which previously contained Rustfmt
configuration text instead of Rust source; the replacement is a read-only CIM
collector (see `docs/CHANGE_MANIFEST.md`).

The platform is defensive and offline:

- no driver load/unload/reconfiguration;
- no kernel memory read or write;
- no live IOCTL dispatch;
- no persistence or shell execution.

## Layers

```
┌──────────────────────────────────────────────────────────────┐
│ apps/kernellab-desktop (React 19 + TypeScript + Tailwind 3.4)│
│   pages → hooks → services/queries → @tauri-apps/api invoke  │
└───────────────────────────────┬──────────────────────────────┘
                                │ invoke / listen (IPC)
┌───────────────────────────────▼──────────────────────────────┐
│ apps/kernellab-desktop/src-tauri (Tauri 2 command shell)     │
│   commands/*  →  ServiceRegistry  →  JobEngine  →  Database  │
└───────────────────────────────┬──────────────────────────────┘
                                │ normal Rust calls
┌───────────────────────────────▼──────────────────────────────┐
│ crates/kernellab-services                                    │
│   services + adapters over the legacy analysis crates        │
└───────┬───────────────┬───────────────┬──────────────────────┘
        │               │               │
┌───────▼──────┐ ┌──────▼───────┐ ┌─────▼────────────────────┐
│ ioctl-core   │ │ driver-      │ │ module-04 / module-05    │
│              │ │ analyzer     │ │ integrity / forensics    │
└──────────────┘ └──────────────┘ └──────────────────────────┘
        shared DTOs: crates/kernellab-contracts
        persistence: crates/kernellab-store (SQLite)
        lifecycle:   crates/kernellab-jobs
```

## Crates

### `kernellab-contracts`

Single source of truth for serialized shapes. It owns `AppError`, `Severity`,
`FindingRecord`, `JobRecord`, `EvidenceMetadata`, `ReportRecord`, `AppSettings`,
`AuditEvent`, `AnalysisEvent`, plus desktop views (`DriverInventoryView`,
`DashboardSnapshot`, `MemoryAnalysisView`). Serde uses `snake_case` enums and
plain field names, so the TypeScript types mirror it one-to-one.

### `kernellab-jobs`

`JobEngine` keeps jobs in a Tokio `RwLock<HashMap<Uuid, JobRecord>>` and enforces
the state machine:

```
queued → running → completed
                 → failed
queued/running   → cancelled
```

Progress is clamped to `0..=100`. Cancellation is a cooperative flag
(`CancellationFlag`) checked by the job runner; it never interrupts the worker
mid-write.

### `kernellab-services`

Adapters map legacy types into contracts instead of duplicating analysis logic:

| Adapter | Legacy source | Mapping |
|---|---|---|
| `adapters::ioctl_core` | `ioctl-core` | decode/encode/findings |
| `adapters::driver_analyzer` | `driver-analyzer` | inventory view, change findings |
| `adapters::module04` | `module-04-driver-integrity` | integrity findings |
| `adapters::module05` | `module-05-memory-forensics` | analysis view and progress |

Services hold in-memory state behind `std::sync::RwLock`; async entry points use
`tokio::task::spawn_blocking` for CPU/disk work. `ServiceRegistry` wires every
service once and is stored in Tauri state.

### `kernellab-store`

SQLite via `rusqlite` with the `bundled` feature (no system SQLite dependency).
Each repository stores a JSON `payload` column plus indexed ordering columns.
Migration `0001_init.sql` creates `jobs`, `findings`, `evidence`, `settings`,
`audit_events`, and `reports`. `Database::open` applies migrations and
`Database::connect` sets `foreign_keys`, WAL journaling, and a 5 s busy timeout.
The store is local-only: `*.sqlite`, WAL, and reports are ignored by Git.

### `apps/kernellab-desktop/src-tauri`

A thin shell:

- `state.rs` roots the database, reports directory, and settings file in the
  platform app-data directory.
- `commands/*` validate input, call services, persist snapshots, write audit
  events, and return typed results or `CommandError`.
- `events/mod.rs` emits the seven `analysis:*` events with the payload version.
- `lib.rs` registers every command in `tauri::generate_handler!`.

The memory-analysis runner:

1. creates a queued `JobRecord` and persists it;
2. emits `analysis:queued`;
3. starts the job and emits `analysis:started`;
4. calls `analyze_blocking` on the blocking pool, emitting `analysis:progress`;
5. emits one `analysis:finding` per finding (capped at 500 per job);
6. persists findings, completes or fails the job, records audit, emits
   `analysis:completed` / `analysis:failed`.

`cancel_job` flips the flag, persists the cancelled record, emits
`analysis:cancelled`, and audits the action.

## Frontend

- React 19 + TypeScript strict mode, Vite 7.
- Tailwind CSS 3.4 (`tailwind.config.ts`, `postcss.config.js`); design tokens
  live in `src/styles/tokens.css` and `src/styles/globals.css`. Existing
  stylesheets under `gui/` are untouched.
- `createHashRouter` keeps deep links working inside the Tauri webview.
- TanStack Query handles caching, polling for job lists, and invalidation after
  mutations.
- `src/services/tauri.ts` is the only module that calls `invoke`. In a plain
  browser (`npm run dev` without Tauri) read-only commands return synthetic
  fixtures from `src/services/demo.ts`; mutating commands fail with a clear
  message. The desktop runtime always uses real Rust commands.

Pages: Dashboard, IOCTL Workbench, Driver Inventory, Driver Integrity, Memory
Forensics, Findings Explorer, Analysis History, Evidence Manager, Reports,
Settings.

## Data flow examples

**IOCTL analysis.** The page decodes a code via `decode_ioctl_hex`, previews
design findings via `ioctl_findings`, then `analyze_ioctl` persists findings,
audits the action, and invalidates the dashboard and explorer caches.

**Driver integrity.** `collect_driver_inventory` or `import_driver_inventory`
populates the service. `enrich_driver_integrity` hashes images (and optionally
checks Authenticode) through module-04 and replaces the current inventory.
`analyze_driver_integrity` compares against the loaded baseline, stores findings,
and audits.

**Memory forensics.** `start_memory_analysis` validates the evidence path,
creates a job, and returns immediately. The UI subscribes to `analysis:*` events
through `useJobProgress`; a terminal event refreshes the persisted result.

## Limits and assumptions

- The app is single-user and local. There is no server, auth layer, or network
  listener.
- Evidence files are synthetic or analyst-supplied and bounded by
  `max_evidence_bytes` (default 256 MiB).
- Driver collection requires Windows PowerShell + CIM; on other platforms the
  command returns a typed `Unsupported` error.
- Integrity verification reads image metadata and hashes files; it never touches
  a loaded driver.
- SQLite writes are last-write-wins snapshots; this is deliberate for a local
  single-analyst workflow.
