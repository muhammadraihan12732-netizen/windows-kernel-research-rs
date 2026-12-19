# Windows Kernel Research & Forensics Lab

Rust-based defensive research toolkit for Windows kernel
interface analysis, driver inventory, integrity verification,
and offline forensic data correlation.

## Current Components

- ioctl-core
- ioctl-analyzer
- wdm-model
- driver-analyzer
- module-04-driver-integrity
- module-05-memory-forensics

## Requirements

- Rust stable
- Cargo
- Windows 10 or Windows 11 for Windows-specific modules

## Build

```powershell
cargo check --workspace
```

## Automation

Script lokal (PowerShell):

```powershell
# Jalankan semua: check + test + demo + validasi sample evidence
powershell -ExecutionPolicy Bypass -File .\scripts\automation.ps1 -Mode all

# Mode lain: check | test | demo | validate-sample
powershell -ExecutionPolicy Bypass -File .\scripts\automation.ps1 -Mode check
```

Daftarkan Scheduled Task Windows (opsional):

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\register-scheduled-task.ps1 -Schedule Daily -At 09:00
```

GitHub Actions workflow juga tersedia di `.github/workflows/workspace-check.yml` untuk menjalankan `cargo check`, `cargo test`, demo `driver-analyzer`, dan validasi sample `module-05-memory-forensics`.

## Quick Commands

```powershell
# Workspace
cargo check --workspace
cargo test --workspace

# Driver analyzer demo (synthetic data)
cargo run -p driver-analyzer -- demo --baseline data/demo-baseline.json --current data/demo-current.json --output reports/demo-report.json

# Module 05 sample validation
cargo run -p module-05-memory-forensics -- validate --evidence crates/module-05-memory-forensics/data/sample_evidence.json
```

## Notes

- Modul Windows (`driver-analyzer`, `module-04-driver-integrity`) memerlukan Windows + PowerShell.
- `module-05-memory-forensics` adalah analyzer offline (read-only) untuk evidence JSON yang sudah dinormalisasi.
- Backend `AnalysisService` pada `module-05-memory-forensics` menyediakan pipeline analisis terstruktur untuk integrasi GUI: progress per tahap, metrik severity/rule/confidence, opsi inventory, dan laporan JSON. Service ini hanya menganalisis file evidence yang diberikan dan tidak mengakses atau mengubah kernel.
- Jangan commit laporan/evidence sensitif; `.gitignore` sudah mengekang output lokal.

## Local Research Dashboard

The workspace includes a local, read-only dashboard. It serves the supplied GUI
from the Rust backend and displays the bundled synthetic Module 05 evidence.
The IOCTL workbench calls `ioctl-core`; it only decodes numeric values and never
sends requests to a device.

```powershell
cargo run -p lab-backend
```

Open `http://127.0.0.1:8787`. The backend binds only to IPv4 loopback, serves
only the allowlisted files in `gui/`, and accepts GET requests only. It does not
collect a live driver inventory or read arbitrary local files. See
`docs/GUI_GUIDE.md`, `docs/API_CONTRACT.md`, and `docs/SECURITY_MODEL.md`.

## KernelLab Studio (Web Frontend + Insights API)

An additional, zero-dependency web frontend lives in `web/` and is served by the
same loopback-only backend at `http://127.0.0.1:8787/studio/` (the original
dashboard at `/` is unchanged). It adds:

- **Findings Explorer** powered by the Module 05 detection engine and bundled
  trusted driver inventory (`/api/findings`, with `severity`, `rule`, and `q` filters).
- **Process map & analytics** with a process tree, scan-only PID candidates,
  network connections, kernel module sizes, and source distributions (`/api/analytics`).
- **Evidence Explorer** with tabbed, searchable raw evidence tables.
- **IOCTL Design Lab** using the existing static `/api/ioctl/decode` endpoint,
  plus local decode history.
- **Global search** across processes, drivers, kernel modules, connections, and
  research modules (`/api/search?q=`).
- **Report export** as JSON or Markdown (`/api/report`, `/api/report?format=markdown`).
- Dark/light theme, keyboard shortcut `Ctrl+K` for search, and responsive layout.

All new endpoints remain GET-only, read-only, and loopback-only, and all assets
are allowlisted in `crates/lab-backend/src/assets.rs`. Frontend helper tests run
with Node's built-in test runner:

```powershell
cd web
npm test
```

See `docs/STUDIO.md` for endpoint details and architecture notes.
