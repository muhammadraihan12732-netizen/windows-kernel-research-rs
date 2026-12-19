# Change Manifest

All changes are additive except one explicitly approved replacement:
`crates/driver-analyzer/src/collector.rs`, which contained Rustfmt
configuration text instead of Rust source. No existing crate, module, test,
fixture, script, `gui/` file, or `lab-backend/` file was deleted or renamed.

## Summary

| Area | Change |
|---|---|
| `crates/driver-analyzer/src/collector.rs` | Replaced with a read-only Windows CIM collector and 9 unit tests |
| Root `Cargo.toml` | Added workspace members and shared dependency versions |
| `.gitignore` | Added build, Node, SQLite, and generated-report rules (fixtures remain tracked) |
| `rust-toolchain.toml` | New: stable channel, rustfmt + clippy, MSVC target |
| `crates/kernellab-contracts` | New shared DTO crate |
| `crates/kernellab-jobs` | New cancellation-aware job engine |
| `crates/kernellab-services` | New service layer adapting legacy crates |
| `crates/kernellab-store` | New SQLite persistence layer |
| `apps/kernellab-desktop` | New Tauri 2 + React 19 desktop application |
| `docs/*` | New architecture, API, security, testing, and manifest docs |
| `.github/workflows/desktop-check.yml` | New additive CI workflow for the desktop stack |

## Existing files modified

### `crates/driver-analyzer/src/collector.rs` (approved replacement)

- Implements `collect_windows() -> Result<DriverInventory, CollectorError>`.
- Runs one fixed, read-only PowerShell CIM query for `Win32_SystemDriver`.
- Parses JSON defensively, validates records, resolves image paths, and sorts
  drivers deterministically by name.
- Handles zero, one, and many drivers, missing/invalid paths, non-Windows hosts,
  PowerShell start failures, non-zero exits, and malformed JSON.
- Adds 9 unit tests covering parsing, validation, ordering, and error paths.
- Performs no driver load/unload/reconfiguration and no kernel memory access.

### `Cargo.toml`

- Kept all existing members (`ioctl-core`, `ioctl-analyzer`, `wdm-model`,
  `driver-analyzer`, `module-04-driver-integrity`, `module-05-memory-forensics`,
  `lab-backend`).
- Added members: `kernellab-contracts`, `kernellab-jobs`, `kernellab-services`,
  `kernellab-store`, `apps/kernellab-desktop/src-tauri`.
- Added workspace dependency versions: `thiserror 2`, `tokio 1.40`,
  `tracing 0.1`, `tracing-subscriber 0.3`, `uuid 1.10`. Existing versions
  (`clap`, `serde`, `serde_json`, `chrono`, `sha2`) were preserved.

### `.gitignore`

- Added `/target/`, Node/Vite output, Tauri `target`/`gen`, SQLite/WAL/SHM, and
  generated desktop reports.
- Added negations for the tracked synthetic fixtures
  (`sample_evidence.json`, `trusted_drivers.json`) so they cannot be ignored by
  the local-output rules.
- Does not ignore source, docs, configuration, or test fixtures.

### `Cargo.lock`

- Updated by Cargo dependency resolution. No dependency was downgraded for an
  existing crate.

### `crates/kernellab-services/src/reports.rs`

- Normalized one HTML template line to ASCII punctuation (middle dot retained;
  no behavior change) while validating the new service layer.

## New crate: `crates/kernellab-contracts`

Files: `Cargo.toml`, `src/lib.rs`, `src/error.rs`, `src/events.rs`,
`src/ids.rs`, `src/models/{mod,severity,finding,job,evidence,report,settings,audit,driver,dashboard,memory}.rs`.

- `AppError` with stable codes and `serde_json` conversion.
- `Severity` (5 levels) and `FindingStatus` / `FindingSource` with `snake_case`
  serde.
- `FindingRecord`, `SeverityCounts`, `score_contribution`.
- `JobState`, `JobKind`, `JobProgress`, `JobError`, `JobRecord`.
- `EvidenceMetadata`, `EvidenceSummary`, `EvidenceValidation`.
- `ReportFormat`, `ReportProvenance`, `ReportRecord`, `score_interpretation`.
- `AppSettings` + `Theme` with defensive defaults and `validate`.
- `AuditEvent`.
- `AnalysisEvent` + `AnalysisEventName` with versioned payload.
- Desktop views: `HostView`, `DriverView`, `DriverInventoryView`,
  `BaselineDiffSummary`, `DashboardSnapshot`, `SystemHealth`,
  `MemoryAnalysisView`.

## New crate: `crates/kernellab-jobs`

Files: `Cargo.toml`, `src/lib.rs`, `src/cancel.rs`, `src/engine.rs`.

- `CancellationFlag` shared with workers.
- `JobEngine` with `create`, `start`, `progress`, `complete`, `fail`, `cancel`,
  `get`, `list`, `is_cancelled`.
- State-machine validation and clamped progress; unit tests for lifecycle and
  cancellation.

## New crate: `crates/kernellab-services`

Files: `Cargo.toml`, `src/lib.rs`, `src/registry.rs`, `src/audit.rs`,
`src/dashboard.rs`, `src/driver_inventory.rs`, `src/evidence.rs`,
`src/findings.rs`, `src/integrity.rs`, `src/ioctl.rs`,
`src/memory_forensics.rs`, `src/reports.rs`, `src/settings.rs`,
`src/adapters/{mod,ioctl_core,driver_analyzer,module04,module05}.rs`.

- Adapters map legacy models into contracts; analysis logic is reused from
  `ioctl-core`, `driver-analyzer`, `module-04-driver-integrity`, and
  `module-05-memory-forensics`.
- Inventory service enforces schema/size/record limits, baseline save/load, and
  deterministic change findings.
- Memory service exposes blocking analysis with progress callbacks.
- Report service writes JSON and self-contained escaped HTML.
- Settings service validates and optionally persists JSON.
- `ServiceRegistry` wires the services for Tauri state.

## New crate: `crates/kernellab-store`

Files: `Cargo.toml`, `migrations/0001_init.sql`, `src/lib.rs`, `src/db.rs`,
`src/migrations.rs`, `src/repositories/{mod,jobs,findings,evidence,settings,audit,reports}.rs`.

- SQLite via `rusqlite 0.32` with `bundled`.
- Tables: `jobs`, `findings`, `evidence`, `settings`, `audit_events`, `reports`.
- JSON payload columns plus indexed ordering columns.
- `Database::open` migrates; `Database::connect` applies WAL, foreign keys, and
  a busy timeout.

## New application: `apps/kernellab-desktop`

### Tauri shell (`src-tauri/`)

Files: `Cargo.toml`, `build.rs`, `tauri.conf.json`,
`capabilities/default.json`, `src/{main,lib,state,errors}.rs`,
`src/commands/{mod,dashboard,ioctl,drivers,integrity,evidence,memory,jobs,findings,reports,settings,audit}.rs`,
`src/events/{mod,schema}.rs`.

- `AppState` roots SQLite, reports, and settings in the app-data directory.
- 36 commands registered in `generate_handler!`.
- Memory analysis runs as a background job with progress/finding events and
  cooperative cancellation.
- All mutating commands persist snapshots and write audit events.
- Restrictive CSP and minimal capability grant (`core:default`, `main` window).

### Frontend (`src/`)

Configuration: `package.json`, `package-lock.json`, `tsconfig.json`,
`tsconfig.node.json`, `vite.config.ts`, `tailwind.config.ts`,
`postcss.config.js`, `index.html`.

Source:

- `main.tsx`, `app/{App,providers,router}.tsx`,
  `layouts/{AppLayout,SidebarLayout}.tsx`.
- `styles/{tokens,globals}.css` (Tailwind 3.4 layers and design tokens).
- `types/{models,commands,events}.ts` mirroring the Rust contracts.
- `services/{tauri,queries,events,demo}.ts`: typed invoke wrapper with a
  synthetic browser-preview fallback.
- `hooks/{useEventSubscription,useJobProgress,useAnalysisJobs}.ts`.
- `lib/ui.ts` formatting helpers.
- Components: `ApplicationSidebar`, `ApplicationHeader`, `DashboardCard`,
  `MetricCard`, `StatusBadge`, `SeverityBadge`, `DataTable`, `SearchInput`,
  `FilterPanel`, `Pagination`, `LoadingState`, `ErrorState`, `EmptyState`,
  `ConfirmationDialog`, `JobProgressPanel`, `ActivityTimeline`,
  `FindingDetailsPanel`, `EvidenceFileCard`.
- Pages: `DashboardPage`, `IoctlWorkbenchPage`, `DriverInventoryPage`,
  `DriverIntegrityPage`, `MemoryForensicsPage`, `FindingsExplorerPage`,
  `AnalysisHistoryPage`, `EvidenceManagerPage`, `ReportsPage`, `SettingsPage`.

## Documentation

- `docs/CHANGE_MANIFEST.md` (this file).
- `docs/DESKTOP_ARCHITECTURE.md` — layers, data flow, limits.
- `docs/API.md` — command and event reference.
- `docs/SECURITY.md` — guardrails, trust boundaries, residual risks.
- `docs/TESTING.md` — commands and current verification results.
- `.github/workflows/desktop-check.yml` — additive CI for format, check, test,
  and frontend build. The existing `workspace-check.yml` was left unchanged.

## Verification

See `docs/TESTING.md` for exact commands and outputs.

- `cargo fmt --all -- --check`: passed.
- `cargo metadata --format-version 1`: passed; `Cargo.lock` updated to include
  the new crates and Tauri 2.13.1.
- `cargo check --workspace`: failed with `link.exe not found` while compiling
  build scripts. No workspace crate reached type checking.
- `cargo test --workspace`: failed with the same linker error.
- `npm install`: passed (144 packages).
- `npm run typecheck`: passed.
- `npm run build`: passed (129 modules).

In this environment the MSVC linker (`link.exe`) is not installed, so Rust
compilation that requires linking cannot complete. Frontend typecheck and
production build pass; Rustfmt and dependency resolution pass. No Rust build or
test success is claimed.
