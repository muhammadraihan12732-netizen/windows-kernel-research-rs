# Architecture

## Workspace boundaries

The original six Rust crates remain unchanged in name and role. The new
`lab-backend` crate is the local HTTP transport for the dashboard. It depends
on `ioctl-core` for decoding and `module-05-memory-forensics` for the typed
synthetic evidence fixture. It does not invoke PowerShell, start external
programs, or access live kernel state.

```text
Browser
  └── GET /, /styles.css, /app.js
      └── lab-backend (127.0.0.1:8787)
          ├── static-asset allowlist
          └── GET /api/*
              ├── ioctl-core: decode + static findings
              └── module-05: synthetic ForensicEvidence fixture
```

## Backend components

- `server.rs` binds the listener, enforces bounded HTTP request headers, checks
  the Host header, supports GET-only requests, and applies response security
  headers.
- `api.rs` defines dashboard DTOs and read-only route behavior. The bundled
  evidence is parsed during startup; invalid fixture JSON prevents startup.
- `assets.rs` embeds and serves exactly `index.html`, `styles.css`, and
  `app.js`. Request paths are matched against an allowlist, not joined to disk
  paths.
- `main.rs` reports startup failures and exits nonzero.

## Data flow

The browser fetches health, overview, and module metadata from the same origin.
The overview counts are computed from the bundled evidence fixture. Evidence is
served via `/api/evidence`. IOCTL input is validated by Rust, decoded by
`ioctl-core`, and returned with design-review findings. JavaScript does not
duplicate CTL_CODE decoding.

The GUI's activity list records actual browser interactions for the current
page session. Decode history is stored locally in browser storage. Neither is
presented as host telemetry.
