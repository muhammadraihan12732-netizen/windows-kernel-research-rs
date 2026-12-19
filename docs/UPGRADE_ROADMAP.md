# Additive Upgrade Roadmap

This roadmap is a plan, not a claim that the work has already been implemented.

## Phase 0 — Baseline and preservation
- Capture original file manifest and SHA-256 hashes.
- Record Rust/Cargo versions and operating system.
- Inspect every crate manifest and source module.
- Identify generated build artifacts separately from source assets; preserve them in this user-requested
  archive unless the user authorizes cleanup.

## Phase 1 — Workspace health
- Verify all intended crates are registered in the root workspace.
- Verify dependency versions and lockfile consistency.
- Run `cargo fmt`, `cargo check`, `cargo test`, and Clippy.
- Add CI matrix coverage for Windows and portable Linux builds where supported.
- Keep Windows-only code behind appropriate `cfg(windows)` boundaries.

## Phase 2 — Input and error safety
- Review JSON parsing and path handling.
- Add size limits and validation for imported evidence.
- Replace avoidable panics with typed errors.
- Add tests for invalid JSON, missing fields, duplicate records, empty data, and boundary values.

## Phase 3 — Driver inventory and integrity
- Document collection source and limitations for every field.
- Separate signature metadata inspection from full trust verification.
- Record hashes and stable identifiers where available.
- Keep baseline comparison deterministic and explain each detection rule.

## Phase 4 — IOCTL and WDM models
- Document bit-field layout and supported device-type/method/access values.
- Add round-trip and boundary tests for IOCTL encode/decode.
- Keep WDM demonstrations as safe user-mode models unless a separately approved driver lab is added.
- Clearly label simulated behavior.

## Phase 5 — Offline memory-forensics data pipeline
- Document the evidence JSON schema and schema version.
- Preserve original evidence and analyze a normalized copy.
- Add provenance, hashes, rule IDs, confidence, and limitations to reports.
- Add synthetic fixtures for benign, suspicious, malformed, and ambiguous cases.
- Do not claim physical-memory acquisition unless an independently validated acquisition component exists.

## Phase 6 — Documentation and release
- Keep original README for history; maintain `README_UPDATED.md` as current handoff.
- Add architecture diagrams and a module capability matrix.
- Publish reproducible build/test instructions.
- Generate a release ZIP with original files preserved and all validation results included.

## Progress log

### 2026-12-18 — GUI and backend hardening
- Phase 2 / Phase 4 / Phase 5 progress: added IOCTL encode input validation (backend-matching
  range checks in UI and browser-preview fallback), memory output-path confinement and inventory
  existence checks, startup hydration for persisted findings/evidence/reports/audit/settings,
  interrupted-job recovery, SHA-256 conflict-safe evidence upsert, finding deduplication with
  status preservation, and source-scoped driver-integrity replacement.
- Frontend: runtime dark/light theme application and CSS-variable tokens, mobile navigation
  drawer with accessibility labels, analyst notes on evidence import, and expanded browser-
  preview read-only command coverage.
- Added Rust regression tests for the new service/repository behavior; execution is pending an
  environment with the MSVC linker (`link.exe`) installed. Frontend production build and Rust
  formatting checks passed on 2026-12-18.
