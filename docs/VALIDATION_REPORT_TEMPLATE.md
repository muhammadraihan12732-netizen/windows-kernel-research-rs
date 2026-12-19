# Validation Report

> Results recorded only from commands actually executed in this environment.
> Planned checks are not reported as passes.

## Environment

- Date/time: 2026-12-18 (local time +07:00)
- OS and version: Windows 10 Pro 22H2, build 19045.6466 (`Microsoft Windows NT 10.0.19045.0`), x86_64
- Rust (`rustc --version`): `rustc 1.100.1 (20ddd0171 2026-11-25)`
- Cargo (`cargo --version`): `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- Target triple: host `x86_64-pc-windows-msvc`
- Node/npm (frontend build): `v22.18.0` / `10.9.3`

## Commands and results

| Check | Command | Result | Notes |
|---|---|---|---|
| Metadata | `cargo metadata --no-deps --format-version 1` | PASS (exit 0) | 12 packages, 12 workspace members. |
| Formatting | `cargo fmt --all -- --check` | PASS (exit 0) | No formatting diffs after formatting edited Rust files. |
| Check | `cargo check --workspace` | BLOCKED (exit 101) | `error: linker \`link.exe\` not found` while compiling build scripts/proc-macros (`proc-macro2`, `quote`, `serde_core`, `zmij`). Also Cargo warning: unused `workspace.package.authors`. |
| Tests | `cargo test --workspace` | BLOCKED (exit 101) | Same missing MSVC linker before workspace code/tests compile; no Rust tests were executed. |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | BLOCKED (exit 101) | Same missing MSVC linker; no Clippy findings available. |
| Frontend build | `cd apps/kernellab-desktop; npm run build` | PASS (exit 0) | `tsc --noEmit && vite build`; 130 modules transformed; `dist/index.html` 0.55 kB, CSS 25.68 kB, JS 447.97 kB; built in 14.70s. |
| Demo | `cargo run -p driver-analyzer -- demo --baseline data/demo-baseline.json --current data/demo-current.json --output reports/demo-report.json` | BLOCKED (exit 101) | Missing `link.exe`; demo report was not generated. |
| Evidence validation | `cargo run -p module-05-memory-forensics -- validate --evidence crates/module-05-memory-forensics/data/sample_evidence.json` | BLOCKED (exit 101) | Missing `link.exe`; evidence validation binary did not run. |

## Findings

- Compilation issues: Rust compilation/type-checking could not start because the environment lacks
  the MSVC linker (`link.exe`) required for `x86_64-pc-windows-msvc` build scripts and proc-macros.
  Install Visual Studio 2017+ Build Tools with the "Desktop development with C++" workload (or an
  equivalent MSVC + Windows SDK toolchain) and rerun `cargo check`/`test`/`clippy`.
  `rustfmt --edition 2021` and `cargo fmt --all -- --check` parsed and formatted all edited Rust
  files successfully, but that is not a substitute for type-checking or tests.
- Test failures: None observed; tests did not execute because of the linker blocker.
- Clippy findings: None observed; Clippy did not execute because of the linker blocker.
- Windows-only limitations: `driver-analyzer` collection uses read-only CIM; signature checks and
  live collection remain unavailable in non-Windows environments. The desktop shell requires the
  Tauri runtime; browser preview uses synthetic fixtures.
- Known unsupported behavior: No kernel-mode driver, live IOCTL dispatch, kernel memory access,
  stealth/persistence, or privilege bypass is implemented. The browser preview is read-only and
  displays a clear message for mutating commands.

## Preservation verification

- Baseline manifest: `%TEMP%\opencode\kernellab-before-manifest.csv`, 17,573 file paths with SHA-256
  hashes (includes 17,341 local `.venv` files). Note: the manifest hashing ran in the background
  while initial edits began, so files edited before their hash was captured may match the
  post-edit snapshot; path-existence verification is still complete.
- Original file count: 17,573
- Original files still present: 17,573 / 17,573 (0 missing)
- Original files unchanged: 220 of 232 non-`.venv` tracked files hashed matched the manifest
  snapshot; 12 differed (`ApplicationHeader.tsx`, `SidebarLayout.tsx`, `services/queries.ts`,
  `commands/evidence.rs`, `commands/memory.rs`, `kernellab-services/src/evidence.rs`,
  `kernellab-services/src/findings.rs`, `kernellab-store/src/repositories/evidence.rs`,
  `CHANGELOG_ADDITIVE.md`, `README_UPDATED.md`, `docs/UPGRADE_ROADMAP.md`,
  `docs/VALIDATION_REPORT_TEMPLATE.md`). Additional source files were edited earlier while the
  background manifest was still running and therefore already matched the post-edit snapshot. See
  `CHANGELOG_ADDITIVE.md` for the full list of intentionally updated source files.
- Added files: `apps/kernellab-desktop/src/lib/theme.ts`; regenerated Vite output under
  `apps/kernellab-desktop/dist/` (gitignored build artifacts).
- Removed original files: 0

## Sign-off

- Reviewer: AI coding agent (OpenCode)
- Date: 2026-12-18
- Commit/revision: working tree without commits (files modified in place; no commit created)
