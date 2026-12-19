# Additive Changelog

## 2026-12-15 — AI handoff and upgrade documentation

Added without replacing existing project files:

- `README_UPDATED.md` — updated project overview and command reference.
- `AGENT_HANDOFF.md` — preservation rules and structured instructions for the next AI coding agent.
- `docs/UPGRADE_ROADMAP.md` — phased technical roadmap.
- `docs/VALIDATION_REPORT_TEMPLATE.md` — template for real build/test results.
- `CHANGELOG_ADDITIVE.md` — this additive change record.

No original source file, manifest, lockfile, script, test, sample data, or report was intentionally
modified by this documentation-only upgrade pack.

Build and test status: not run as part of this packaging step.

## 2026-12-18 — Desktop GUI and Rust backend hardening

Scope: continue the TypeScript + Tailwind desktop GUI (`apps/kernellab-desktop`) and harden the
Rust backend (`kernellab-*` crates and Tauri commands). All changes remain defensive and
read-only; no kernel writes, driver loading, live IOCTL dispatch, or privilege changes were added.
No existing file was deleted or renamed, and the legacy `gui/` dashboard was not modified.

### Rust services and persistence
- `kernellab-services/src/findings.rs`: added fingerprint-based `upsert_many` (preserves existing
  ids and analyst workflow status), `replace_by_source`, and `replace_all` for startup hydration;
  added unit tests for deduplication, status preservation, source replacement, and hydration.
- `kernellab-services/src/evidence.rs`: added `import_with_notes` so analyst notes are stored with
  metadata and re-imports resolve to the existing SHA-256 record; added `hydrate`; added tests for
  notes and re-import deduplication.
- `kernellab-services/src/reports.rs` and `audit.rs`: added startup `hydrate` helpers; audit
  hydration sorts newest-first and respects the service limit with a regression test.
- `kernellab-store/src/repositories/findings.rs`: added atomic `replace_for_source` (delete stale
  rows for a source plus upsert new rows).
- `kernellab-store/src/repositories/evidence.rs`: upsert now resolves the `sha256` unique
  constraint by replacing a conflicting older id instead of failing; added repository tests for
  SHA-256 conflict resolution and in-place updates.
- Added regression tests only; `cargo test` could not run in this environment because the MSVC
  linker (`link.exe`) is absent (see `docs/VALIDATION_REPORT_TEMPLATE.md`).

### Tauri desktop backend
- `src-tauri/src/state.rs`: `AppState::new` now hydrates persisted findings, evidence metadata,
  reports, audit events, and settings (JSON file first, SQLite fallback) and marks interrupted
  non-terminal jobs as failed with a persisted `jobs.recover` audit event.
- `commands/ioctl.rs`: repeated `analyze_ioctl` calls deduplicate findings and preserve existing
  workflow status; returns the resolved records.
- `commands/integrity.rs`: driver-integrity analysis replaces prior `driver_integrity` findings in
  memory and in SQLite, avoiding stale/duplicate rows.
- `commands/evidence.rs`: `import_evidence` accepts optional `notes`; persistence errors surface
  to the caller; `list_evidence` merges live and persisted data with id/SHA-256 dedupe.
- `commands/jobs.rs`: `list_jobs` merges live and persisted jobs (live wins) sorted newest-first;
  `cancel_job` reports a typed invalid-state error for persisted terminal jobs.
- `commands/audit.rs`: `list_audit_events` merges in-memory and persisted events by id, sorted
  newest-first with limit applied after merging.
- `commands/memory.rs`: validates optional inventory file exists, confines optional `output_path`
  to `reports_dir` (rejecting absolute/`..` escapes), and marks jobs failed/persists/emits
  `analysis:failed` if the runner exits early with an error or initial persistence fails.
- `commands/drivers.rs`: inventory export now records an audit event.

### TypeScript + Tailwind GUI
- `IoctlWorkbenchPage.tsx`: strict decimal/0x-hex parsing with range validation (device type
  0–0xFFFF, function 0–0xFFF), inline error/status alerts, and disabled save when no decoded value.
- `services/demo.ts`: encode/decode validation matches backend constraints; added browser-preview
  read-only coverage for `get_evidence`, `get_report`, `get_job`, and `settings_path`.
- `EvidenceManagerPage.tsx` / `types/commands.ts` / `services/queries.ts`: analyst notes are sent
  with evidence imports; added typed helpers for `get_evidence`, `get_report`, and `get_job`.
- Theme: Tailwind colors now use CSS RGB variables (`styles/tokens.css`, `tailwind.config.ts`),
  added a `:root.light` token override (default `:root` stays dark), and `lib/theme.ts` applies the
  saved theme to `document.documentElement` on startup and when settings are saved.
- Navigation/accessibility: added a mobile navigation drawer below `lg`, Escape/backdrop/close
  handling, skip-to-main-content link, and hamburger/ARIA labels in `ApplicationHeader`,
  `ApplicationSidebar`, `SidebarLayout`, and `AppLayout`.
- `MemoryForensicsPage.tsx`: clarified that custom output paths are resolved inside `reports/`.
- `AnalysisHistoryPage.tsx`: clears cancel dialog on cancellation error.

### Compatibility
- Database schema version is unchanged (no migration required); startup hydration tolerates older
  databases.
- `import_evidence` gained an optional `notes` argument, so existing callers remain valid.
- Legacy `gui/` files and sample forensic data are unchanged; evidence files remain read-only.

### Validation status (see `docs/VALIDATION_REPORT_TEMPLATE.md` for exact commands/output)
- PASS: `npm run build` in `apps/kernellab-desktop` (`tsc --noEmit && vite build`).
- PASS: `cargo fmt --all -- --check`.
- PASS: `cargo metadata --no-deps --format-version 1` (12 packages/members).
- BLOCKED: `cargo check`, `cargo test`, `cargo clippy` fail before compiling workspace code
  because `link.exe` (Visual Studio Build Tools / Windows SDK) is not installed on this machine.
