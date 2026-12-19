# Windows Kernel Research & Forensics Lab — Updated Handoff

> Additive upgrade pack. The original project files are preserved unchanged.
> This document is an updated entry point for the next AI coding agent.

## Project purpose

A Rust workspace for defensive Windows kernel research, driver inventory and integrity review,
IOCTL interface analysis, WDM behavior modeling, and offline forensic evidence analysis.

This repository is a research/learning toolkit. It is **not** represented as a production kernel
driver, EDR product, memory acquisition engine, or proof that a machine is compromised.

## Existing workspace crates

The original `Cargo.toml` currently lists these six workspace members:

| Crate | Intended responsibility |
|---|---|
| `ioctl-core` | IOCTL code definitions, protocol models, and validation |
| `ioctl-analyzer` | CLI entry point for IOCTL analysis |
| `wdm-model` | Safe, user-mode models of selected WDM concepts |
| `driver-analyzer` | Driver inventory/baseline comparison and detection |
| `module-04-driver-integrity` | Driver metadata, signature/integrity checks |
| `module-05-memory-forensics` | Offline analysis and correlation of normalized evidence |

Do not assume that a module name means a native kernel driver exists. Verify implementation
and build targets before documenting capabilities.

## Existing commands

Run from the repository root:

```powershell
cargo metadata --no-deps --format-version 1
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Existing project-specific commands documented by the original README:

```powershell
cargo run -p driver-analyzer -- demo --baseline data/demo-baseline.json --current data/demo-current.json --output reports/demo-report.json

cargo run -p module-05-memory-forensics -- validate --evidence crates/module-05-memory-forensics/data/sample_evidence.json
```

PowerShell automation is available at `scripts/automation.ps1`. Inspect its parameters before use.

## Upgrade policy

1. Preserve all existing files and behavior unless a change is explicitly justified.
2. Do not delete, rename, or silently replace existing modules, sample data, tests, scripts,
   reports, or configuration.
3. Prefer new files and backward-compatible changes. If a migration is unavoidable, document
   the old path, new path, compatibility impact, and rollback procedure.
4. Do not invent successful build/test results. Record the exact command, OS, toolchain, exit code,
   and relevant output for every verification claim.
5. Keep synthetic/demo evidence clearly labeled as synthetic.
6. Keep forensic inputs read-only. Never modify source evidence in place.
7. Do not add kernel hooks, stealth, persistence, exploit execution, credential access, or
   security-control bypass functionality.
8. Any future driver experiment must be isolated in a separate, explicitly gated lab component,
   use documented Microsoft interfaces, and be tested in a disposable VM with snapshots.

## Suggested next-agent workflow

- Read `AGENT_HANDOFF.md` and `docs/UPGRADE_ROADMAP.md`.
- Inventory all source files and compare the actual code to the README.
- Run formatting, metadata, check, test, and Clippy commands.
- Fix compilation and correctness defects in small, reviewable commits.
- Add regression tests before changing detection or parsing behavior.
- Update documentation and `CHANGELOG_ADDITIVE.md`.
- Produce a validation report; do not claim Windows-driver functionality unless a real WDK
  build and VM test prove it.

## Desktop application addendum (2026-12-18)

The workspace manifest now registers 12 members: the six analysis crates above plus
`lab-backend`, `kernellab-contracts`, `kernellab-jobs`, `kernellab-services`, `kernellab-store`,
and the Tauri shell `apps/kernellab-desktop/src-tauri`.

The desktop GUI lives in `apps/kernellab-desktop` (React 19, TypeScript strict, Vite 7,
Tailwind CSS 3.4, TanStack Query). Browser preview uses clearly labeled synthetic fixtures from
`src/services/demo.ts`; the Tauri runtime calls the Rust command surface.

New/updated behavior:
- Backend startup hydrates persisted findings, evidence, reports, audit events, settings, and
  recovers interrupted jobs as failed.
- Repeated IOCTL analyses and driver-integrity analyses deduplicate/replace findings instead of
  stacking duplicates; analyst workflow status is preserved.
- Evidence imports accept optional analyst notes and remain SHA-256 deduplicated; evidence files
  are never modified.
- Memory-analysis output paths are confined to the application `reports/` directory and optional
  inventory paths must exist.
- The saved theme (dark/light) is applied at runtime; light theme tokens use CSS variables.
- A mobile navigation drawer (below `lg`) and skip-to-content link improve small-screen and
  keyboard access.

Frontend verification:

```powershell
cd apps/kernellab-desktop
npm run build
```

Backend verification is documented in `docs/VALIDATION_REPORT_TEMPLATE.md`. On this machine
`cargo check`/`test`/`clippy` are blocked by a missing MSVC linker (`link.exe`); install Visual
Studio Build Tools with the C++ workload (or an equivalent MSVC + Windows SDK toolchain) and rerun
the commands before claiming Rust test results.

## Important scope note

The existing project uses Rust edition 2021. Do not change edition or dependency versions
automatically. First check the installed stable toolchain, crate compatibility, MSRV, and lockfile.
