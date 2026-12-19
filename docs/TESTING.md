# Testing and Verification

## Environment

| Item | Value |
|---|---|
| OS | Windows (win32) |
| Rust | 1.100.1 (stable channel) |
| Cargo | 1.100.1 |
| Target | `x86_64-pc-windows-msvc` |
| Node | 22.18.0 |
| npm | 11.7.0 |
| Workspace | `D:\unduhan\windows-kernel-research-rs` |

Known blocker: the Visual Studio C++ build tools (MSVC linker) are not
installed in this environment. `link.exe` is unavailable, so Rust targets that
must link executables (including build scripts, proc-macro crates, test
binaries, and the Tauri binary) cannot finish. This is an environment issue, not
a claim about the source.

## Commands

Run from the repository root unless noted.

```powershell
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace

cd apps/kernellab-desktop
npm ci
npm run typecheck
npm run build
```

The Tauri context embeds the frontend `dist/` directory at compile time, so build
the frontend before `cargo check` when `dist/` is absent.

## Current results

| Check | Result | Notes |
|---|---|---|
| `cargo fmt --all -- --check` | Passed (exit 0) | No formatting diffs |
| `cargo metadata --format-version 1 --no-deps` | Passed (exit 0) | Workspace graph resolves |
| `cargo metadata --format-version 1` | Passed (exit 0) | Full dependency resolution; `Cargo.lock` updated |
| `npm install --no-fund --no-audit` | Passed (exit 0) | 144 packages added |
| `npm run typecheck` | Passed (exit 0) | `tsc --noEmit`, strict mode |
| `npm run build` | Passed (exit 0) | 129 modules; JS 443.62 kB, CSS 22.32 kB |
| `cargo check --workspace` | Failed (exit 101) | `error: linker link.exe not found` while compiling `quote`, `proc-macro2`, `serde_core` build scripts |
| `cargo test --workspace` | Failed (exit 101) | Same linker error; test binaries cannot be produced |
| Tauri binary run (`npm run tauri dev`) | Not verified | Same linker blocker |

Exact `cargo check` failure:

```
error: linker `link.exe` not found
  |
  = note: program not found
note: the msvc targets depend on the msvc linker but `link.exe` was not found
note: please ensure that Visual Studio 2017 or later, or Build Tools for Visual Studio were installed with the Visual C++ option
error: could not compile `quote` (build script) due to 1 previous error
error: could not compile `serde_core` (build script) due to 1 previous error
error: could not compile `proc-macro2` (build script) due to 1 previous error
```

`cargo check` also reports one non-fatal manifest warning: the pre-existing
`workspace.package.authors` field is not inherited by any member. It was left in
place to avoid changing existing configuration.

No compile-time type errors in the new Rust code could be observed because Cargo
stops at the linker before checking the workspace crates. Rust support is
therefore unverified in this environment, not proven correct.

Exact blame for the Rust checks is the missing MSVC linker. To validate on a
prepared machine, install Visual Studio Build Tools with "Desktop development
with C++" and the Windows SDK, confirm `rustup show` reports the MSVC target,
then rerun the commands above.

## What is covered without a linker

- Frontend: TypeScript strict typecheck and a full Vite production build.
- Formatting: workspace-wide rustfmt check.
- Dependency graph: Cargo metadata resolution (including the Tauri app crate).
- Pure-Rust unit tests are written for contracts, the job engine, services,
  the store, and the collector; they are expected to run once linking works.

## Test inventory

| Crate | Focus |
|---|---|
| `driver-analyzer` | CIM JSON parsing, empty/single/many drivers, invalid payloads, deterministic ordering, missing path handling (9 tests) |
| `kernellab-contracts` | Severity weights, finding filters, settings validation, event schema, report score boundaries |
| `kernellab-jobs` | queued → running → completed, invalid transitions, progress clamping, cancellation, failure, listing |
| `kernellab-services` | inventory validation and diffs, evidence import/dedup, findings filters/status, report escaping, memory analysis progress |
| `kernellab-store` | migration, database reopen, repository round-trips |

## Manual smoke test (after a successful build)

1. `npm run tauri dev` from `apps/kernellab-desktop`.
2. Dashboard shows read-only health and zeroed counts on first run.
3. IOCTL Workbench: decode `0x80002003`; expect `METHOD_NEITHER` and
   `FILE_ANY_ACCESS`; save findings and confirm the explorer updates.
4. Driver Inventory: collect live inventory on Windows; confirm the driver count
   and host identity. Import a fixture and export it again.
5. Driver Integrity: enrich hashes, save a baseline, change the imported file,
   reload the baseline, and compare; confirm change findings appear.
6. Memory Forensics: start analysis with
   `crates/module-05-memory-forensics/data/sample_evidence.json`; confirm
   `analysis:*` progress, completion, and persisted findings. Repeat and cancel
   a longer run.
7. Evidence Manager: import the sample; confirm SHA-256 and size; re-import and
   confirm deduplication.
8. Reports: generate HTML and JSON; open the HTML and confirm escaping and the
   disclaimer.
9. Settings: change the log level and evidence limit; confirm validation rejects
   unsupported log levels and that read-only stays locked.
10. Analysis History: confirm jobs persist after restart and audit entries are
    listed newest first.

## Reporting guideline

Do not claim a Rust build or test passed unless the exact command completed with
exit code 0 in the target environment. Record failures verbatim, including the
toolchain and missing component.
