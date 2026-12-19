# KernelLab Desktop Security Model

## Purpose

KernelLab is a local, single-analyst, defensive forensics workbench. It inspects
IOCTL contracts, driver inventories, driver image metadata, and synthetic memory
evidence. It is not an offensive tooling platform and does not provide kernel
read/write primitives.

## Non-goals and hard guardrails

The following are absent from the implementation, not merely disabled in the UI:

- driver loading, unloading, starting, stopping, or reconfiguration;
- kernel memory read or write;
- live IOCTL dispatch to any device;
- arbitrary shell or PowerShell command execution from user input;
- persistence, autostart, or service installation;
- network listeners, telemetry, or evidence upload.

The only PowerShell invocation is the fixed CIM query in
`crates/driver-analyzer/src/collector.rs`. The command string is a constant; no
user input is interpolated into it. It queries `Win32_SystemDriver` and returns
JSON that is validated before use.

`AppSettings::validate` rejects `read_only: false`, so the backend refuses to
enter a write mode even if the IPC layer is compromised or a caller is modified.

## Trust boundaries

1. **Frontend → Tauri IPC.** Only commands registered in
   `tauri::generate_handler!` are callable. The capability file
   (`capabilities/default.json`) grants `core:default` to the `main` window only.
   There are no shell, filesystem, HTTP, or process plugins enabled.
2. **Tauri → services.** Commands validate arguments (IDs, paths, case IDs,
   formats) before calling services. Service methods re-validate critical input,
   such as inventory schema versions and record counts.
3. **Services → legacy crates.** The adapters translate models; analysis logic
   stays in the existing crates.
4. **Store.** SQLite is local to the app-data directory. The database stores
   metadata and serialized contracts, not raw evidence content.

## Input validation

- UUIDs from the UI are parsed; malformed IDs return `invalid_input`.
- File paths are trimmed and checked for emptiness. Missing evidence or
  inventory files return `not_found`.
- Evidence files are bounded by `max_evidence_bytes` (default 256 MiB) and
  hashed before analysis.
- Imported driver inventories are capped at 256 MiB and 100,000 records, must
  use schema version 1, must have a host identity, and may not contain unnamed
  drivers.
- IOCTL decoding accepts a 32-bit value; the browser preview mirrors the same
  bit fields.
- Report `case_id` is sanitized for the filename and HTML-escaped in output.
- Finding text is escaped in HTML reports (`&`, `<`, `>`, `"`, `'`), preventing
  fixture-driven script injection.

## Content Security Policy

`tauri.conf.json` sets a restrictive CSP:

```
default-src 'self';
style-src 'self' 'unsafe-inline';
img-src 'self' data:;
font-src 'self' data:;
connect-src ipc: http://ipc.localhost http://localhost:1420 ws://localhost:1420
```

`unsafe-inline` for styles is required by React inline styles and Tailwind
utilities. Scripts are restricted to bundled assets (`'self'`); no remote code
or fonts are loaded. The localhost entries exist only for Vite dev HMR.

## Data handling

- The UI never sends evidence, findings, or settings off the machine.
- Audit entries contain action names, actor labels, and short details such as
  counts and case IDs. They must not contain credentials, tokens, or raw
  evidence content; command code follows that rule.
- SQLite files, WAL/SHM files, and generated reports are excluded from version
  control by `.gitignore`.
- Evidence imports are read-only; the source file is hashed, never rewritten.

## Analysis honesty

Findings are heuristic indicators. Every report and the UI repeat the
disclaimer that findings are not proof of compromise, malware, or vulnerability.
Confidence is supplied by the source module and displayed verbatim.

## Residual risks

- A malicious evidence file is parsed by module-05. The importer validates
  shape and bounds, but parsers can still have bugs; analyze untrusted input in
  a disposable VM.
- CIM output comes from the local Windows host and could be influenced by a
  compromised system. Collection is evidence of reported state, not proof.
- Hash and signature checks read files on disk. A privileged attacker can race
  file replacement between hashing and other operations; treat results as
  point-in-time observations.
- The Tauri webview and OS are part of the trusted computing base. Keep Windows,
  WebView2, and dependencies patched.
- Local files written by the app (database, reports, settings) inherit the
  user's profile permissions. Use OS account separation for multi-analyst hosts.

## Reporting a security issue

Do not include live malware, credentials, or sensitive evidence in a report.
Provide a minimal reproduction using synthetic fixtures and the exact
command/version output.
