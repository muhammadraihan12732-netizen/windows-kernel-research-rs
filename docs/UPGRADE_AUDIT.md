# Workspace Upgrade Audit

Audit scope: the supplied `windows-kernel-research-rs-5mb-additive-upgrade.zip`,
all six workspace crates, their source and tests, manifests, scripts, sample data,
and CI workflow. The archive was extracted into a staging directory and compared
against the workspace before edits. The SHA-256 manifest is retained in the
session workspace; the repository's original manifest is `docs/ORIGINAL_FILE_MANIFEST.json`.

## Module capability matrix

| Module | Implemented behavior | Boundary / verification |
|---|---|---|
| 01 `ioctl-core` | CTL_CODE encode/decode, field validation, static IOCTL design findings, buffer length checks, binary request header parser | Offline library; does not issue device requests |
| 02 `ioctl-analyzer` | CLI encode, decode, and analyze commands | Consumes numeric IOCTL values; findings are heuristics |
| 03 `wdm-model` | User-mode IRP lifecycle, device access policy, buffer contract, and buffered GET_VERSION/ECHO dispatch simulator | No real Windows DEVICE_OBJECT/DRIVER_OBJECT or kernel dispatch |
| 04 `driver-analyzer` | CIM driver inventory, JSON baseline, path normalization, change/anomaly findings, JSON reports, synthetic demo | PowerShell read-only collector; only CIM-visible services |
| 04 integrity extension | SHA-256, PowerShell Authenticode metadata, integrity baseline comparison, signature/hash findings | Authenticode metadata is not full catalog/trust-chain verification; Windows-only live operations |
| 05 `module-05-memory-forensics` | Bounded JSON import, normalization, process/driver correlation, seven heuristic rules, scoring, progress API, JSON report | Offline normalized evidence only; no acquisition or automatic Volatility plugin parser |

The crate named `wdm-model` is a simulator, not a native driver. The Module 05
sample and trusted inventory are synthetic training fixtures.

## Review findings and changes

- Corrected Module 03 file existence handling: only `NotFound` is reported as
  missing; other metadata failures remain unknown.
- Hardened Module 05 bounded JSON reads against a file growing after the initial
  metadata check.
- Added SHA-256 provenance for imported evidence and optional driver inventory to
  generated reports while retaining the legacy importer and report builder APIs.
- Added regression coverage for file-status semantics, bounded reads, input
  hashes, and the analysis service provenance path.
- Added no CI automation; the supplied CI workflow remains unchanged.

## Compatibility and limitations

- Existing crate names and CLI commands remain available.
- Existing Module 05 inventory JSON is accepted, including `image_path` and
  `signer_subject` fields from the Module 03/04 inventory.
- Report JSON gains additive provenance/version fields; consumers should ignore
  unknown fields when reading reports.
- Volatility 3 remains an external tool. Plugin-specific JSON must be normalized
  before import.
- Detection output is triage guidance, not a malware verdict.
- PowerShell CIM and Authenticode paths require real Windows integration testing.

## Preservation

The archive manifest contained 165 files. Before source edits, all 165 were
present and byte-identical in the workspace; seven archive documentation and
verification files were added without overwriting existing paths. Source edits
are limited to the files listed above and regression test/documentation
additions; no original module or sample was deleted.
