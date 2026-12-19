# Dashboard Integration Changelog

## Added

- `crates/lab-backend/`: loopback-only read-only HTTP server, typed API DTOs,
  request validation, bounded headers, security headers, static asset allowlist,
  fixture-backed overview/evidence APIs, and Rust tests.
- `gui/`: canonical GUI copied from the supplied v0.3 package.
- Dashboard API and security documentation.

## Updated

- Root `Cargo.toml`: added the `lab-backend` workspace member.
- Root `README.md`: documented dashboard startup and limitations.
- GUI: removed external font dependencies, added reduced-motion support and
  mobile menu accessibility state, improved disconnected/retry state, and
  removed decorative percentage bars that did not represent returned data.
- GUI: added synthetic driver/integrity/evidence views and a JSON report export
  that marks its fixture source and generation metadata.

## Preserved

The existing six crates, their source modules, names, sample evidence, and
workspace commands are retained. The dashboard does not replace existing
command-line interfaces or analysis services.

## Verification note

`cargo metadata`, backend-only formatting, and JavaScript syntax validation
passed. Rust build/test verification is blocked by the missing MSVC linker.
Full-workspace checks are also blocked by the existing invalid
`crates/driver-analyzer/src/collector.rs`; see `UPGRADE_BASELINE.md`.
