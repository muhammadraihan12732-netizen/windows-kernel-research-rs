# Module 05 — Windows Memory Forensics Engine

Rust-based offline analysis of authorized Windows memory-analysis evidence.
The tool imports normalized JSON, correlates process and driver artifacts,
reports indicators for review, and never opens or changes a target system.

## Capabilities

- Import process, scan, kernel-module, driver, and network evidence
- Correlate process-list and process-scan records
- Compare memory-driver records with a Modul 04/03 JSON inventory
- Detect hash, signature, process, and module-name indicators
- Score and write structured JSON reports
- Validate evidence JSON without executing its contents

## Requirements

- Rust stable and Cargo
- Volatility 3 for producing external evidence exports
- Authorized evidence in the normalized JSON schema

Volatility is run separately. Its plugin output may require an adapter before
it matches this crate's `ForensicEvidence` schema.

Example authorized exports (run in the Volatility 3 environment):

```powershell
python vol.py -f memory.raw -r json windows.pslist
python vol.py -f memory.raw -r json windows.psscan
python vol.py -f memory.raw -r json windows.modules
python vol.py -f memory.raw -r json windows.driverscan
python vol.py -f memory.raw -r json windows.netscan
```

## Build and test

Run from the workspace root:

```powershell
cargo check -p module-05-memory-forensics
cargo test -p module-05-memory-forensics
cargo build -p module-05-memory-forensics --release
```

## Usage

Validate the sample:

```powershell
cargo run -p module-05-memory-forensics -- validate --evidence crates/module-05-memory-forensics/data/sample_evidence.json
```

Analyze evidence and compare an optional driver inventory:

```powershell
cargo run -p module-05-memory-forensics -- analyze --evidence crates/module-05-memory-forensics/data/sample_evidence.json --inventory crates/module-05-memory-forensics/data/trusted_drivers.json --output crates/module-05-memory-forensics/reports/forensic-report.json
```

To analyze without a driver inventory, omit `--inventory`.

## Volatility 3 workflow

Run Volatility separately against an authorized memory image and export the
relevant plugins (for example `pslist`, `psscan`, `modules`, `driverscan`, and
`netscan`). Convert those plugin-specific outputs into the normalized evidence
schema before importing them. This application does not execute evidence data
or invoke Volatility itself.

## Safety and limitations

- This is a read-only offline analyzer; it does not acquire memory.
- It does not read arbitrary kernel memory, load drivers, or change target
  configuration.
- A process-list discrepancy may reflect timing or incomplete evidence.
- An unmatched driver is not, by itself, proof of a hidden or malicious driver.
- Memory and disk hashes are compared only when both records identify the same
  normalized path and both values are valid SHA-256 strings; even then, confirm
  that the extraction methods are comparable.
- A user-writable path or unsigned status is an investigation indicator, not a
  malware verdict.
- Protect the evidence, reports, and chain-of-custody records separately.

`config/analyzer.json` documents safety and input limits; record limits are
currently enforced in the importer rather than dynamically loaded from config.
Generated reports and evidence can contain sensitive system details, so review
them before sharing or committing.

This is an educational forensic prototype, not a certified acquisition or
evidence-preservation tool.
