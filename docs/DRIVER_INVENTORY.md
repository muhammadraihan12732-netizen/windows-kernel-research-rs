# Windows Driver Inventory & Detection Engine

## Overview

A Rust-based defensive driver inventory and detection system.

## Data Sources

The live collector queries:

- Win32_SystemDriver
- Win32_OperatingSystem

PowerShell provides read-only CIM data.
Rust performs all parsing, normalization, detection,
baseline comparison, and reporting.

## Inventory Fields

- Name
- DisplayName
- State
- StartMode
- PathName
- ServiceType
- Started
- StartName
- ErrorControl
- Description

## Detection Rules

| Rule ID | Description |
|---|---|
| DRV-000 | No basic detection rule triggered |
| DRV-001 | New driver |
| DRV-002 | Baseline driver missing |
| DRV-003 | Image path changed |
| DRV-004 | Start mode changed |
| DRV-005 | Service type changed |
| DRV-006 | Image file missing |
| DRV-007 | User-writable location |
| DRV-008 | Runtime state changed |
| DRV-009 | Duplicate service name |
| DRV-010 | Image path unresolved |

## Limitations

The inventory is based on CIM-visible driver services.

It does not guarantee visibility of every loaded kernel module,
hidden object, manually mapped image, or compromised kernel component.

A baseline comparison is only as trustworthy as its original
collection and storage.

Findings are indicators for investigation, not malware verdicts.

## Commands

Create baseline:

    cargo run -p driver-analyzer -- baseline

Collect inventory:

    cargo run -p driver-analyzer -- inventory

Scan:

    cargo run -p driver-analyzer -- scan

Demo:

    cargo run -p driver-analyzer -- demo

Driver image hashes and Authenticode signature checks are provided by
`module-04-driver-integrity`. See its README for baseline and scan commands.