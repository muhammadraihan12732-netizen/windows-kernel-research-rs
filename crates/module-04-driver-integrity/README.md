# Module 04 - Windows Driver Integrity Analyzer

Defensive Windows driver inventory and integrity monitoring
implemented entirely in Rust.

## Features

- Windows driver inventory using CIM
- SHA-256 file fingerprinting
- Authenticode signature inspection
- JSON baseline management
- Driver change detection
- Configurable detection rules
- Structured JSON reports
- Unit and integration tests

## Requirements

- Windows 10 or Windows 11
- Rust stable toolchain
- PowerShell
- Access to the driver files being inspected

## Build

Run these commands from the workspace root:

```powershell
cargo check
cargo test
cargo build --release
```

## Usage

Create baseline:

```powershell
cargo run -p module-04-driver-integrity -- baseline
```

Inspect drivers:

```powershell
cargo run -p module-04-driver-integrity -- inspect
```

Run integrity analysis:

```powershell
cargo run -p module-04-driver-integrity -- scan
```

The analyzer reads settings from
`crates/module-04-driver-integrity/config/analyzer.json` by default.
Output paths are relative to the workspace root.
The configuration enables the inventory, hash, path, startup mode, signature
status, and unsigned-driver rules by default. SHA-256 changes and invalid
signatures are review indicators, not malware verdicts.

Integrity findings add `DRV-011` for a changed SHA-256, `DRV-012` for a
non-valid signature requiring review, `DRV-013` when an expected hash cannot be
calculated, `DRV-014` for a changed Authenticode status, and `DRV-015` for an
unsigned image. Earlier inventory rules are reused from `driver-analyzer`.

## Security Model

This tool performs read-only defensive analysis.

It does not:

- Load or install kernel drivers
- Read or write arbitrary kernel memory
- Modify driver configurations
- Disable Windows security mechanisms
- Hide processes or files
- Establish persistence

## Limitations

- CIM inventory is not a complete view of kernel state.
- SHA-256 changes are not proof of malware.
- Authenticode status requires contextual interpretation.
- `Get-AuthenticodeSignature` does not independently verify catalog membership
  for every driver image.
- Access restrictions may prevent file inspection.
- Baseline integrity must be protected separately.
- The tool is not a replacement for EDR or forensic analysis.

## Research Use

Use this project for defensive security research,
driver integrity monitoring, and incident response exercises.
