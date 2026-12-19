# Dashboard Integration Baseline

## Repository inventory

The existing workspace is a Rust 2021 workspace. Its six original crates are
preserved:

| Crate | Responsibility | Dashboard exposure |
|---|---|---|
| `ioctl-core` | CTL_CODE decoding, field validation, buffer contract checks, and static design findings | Used by `/api/ioctl/decode` |
| `ioctl-analyzer` | Offline CLI for IOCTL analysis | Not invoked by the HTTP server |
| `wdm-model` | User-mode simulation of selected WDM/IRP concepts | Not a kernel driver and not invoked by the HTTP server |
| `driver-analyzer` | Windows CIM inventory, baselines, change findings, reports | Not exposed by the dashboard |
| `module-04-driver-integrity` | Hash, signature metadata, integrity baselines, and reports | Not exposed by the dashboard |
| `module-05-memory-forensics` | Offline normalized evidence models, correlation, detection, and reports | Supplies the synthetic fixture model and sample |

`lab-backend` is an additive seventh crate. `gui/` is the canonical static
dashboard. No existing crate or API was renamed.

## Supplied packages

- `windows-kernel-research-lab-GUI-expanded-v0.3.zip` supplied `index.html`,
  `styles.css`, `app.js`, and `README_GUI.md`.
- `KernelLab-Advanced-GUI-Rust-Backend-Prompt.zip` supplied the implementation
  specification and checklist; it did not contain backend Rust source.
- The GUI's Google Fonts references were removed. All assets are served locally.
- The backend reuses `ioctl-core` for IOCTL decoding and the Module 05 evidence
  DTO/sample for the synthetic snapshot.

## Baseline and current validation status

| Check | Result |
|---|---|
| `cargo metadata --no-deps --format-version 1 --locked` | Passed after adding `lab-backend` |
| `cargo fmt -p lab-backend -- --check` | Passed |
| `node --check gui/app.js` | Passed |
| `cargo check -p lab-backend` | Blocked: `link.exe` is not installed for the active MSVC target |
| `cargo test -p lab-backend --locked` | Blocked before test compilation: missing `link.exe` |
| `cargo check --workspace --locked` | Blocked before workspace compilation: missing `link.exe` |
| `cargo test --workspace --locked` | Blocked before test compilation: missing `link.exe` |
| `cargo fmt --all -- --check` | Blocked: parser reaches invalid `max_width = 100` text in `collector.rs` |

At entry to this integration task, `crates/driver-analyzer/src/collector.rs`
contained Rustfmt configuration text rather than Rust source. It is an existing
workspace blocker and was not modified during this dashboard integration.
Restoration requires a separately approved repair. The active target is
`x86_64-pc-windows-msvc`; the MSVC linker is unavailable in this environment.
Consequently, do not treat metadata or frontend checks as proof that the Rust
backend compiles or that workspace tests pass.

## Risks and boundaries

- The dashboard displays synthetic evidence only; it does not collect current
  host or driver telemetry.
- Driver analysis and integrity crates are not presented as operational UI
  modules because the dashboard does not expose those capabilities.
- The backend is synchronous and intended for a single-user local dashboard,
  not a remote service or high-throughput API.
