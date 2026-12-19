# Dashboard API Contract

The service listens on `127.0.0.1:8787`. All endpoints are same-origin,
read-only GET requests. JSON responses use UTF-8. Errors use
`{"error":"message","code":"stable_code"}`.

| Method and path | Success response | Errors / data source |
|---|---|---|
| `GET /api/health` | `{status, version, data_source, read_only}` | `data_source` is `synthetic` |
| `GET /api/version` | Same fields as health | Backend package version |
| `GET /api/overview` | Host label, OS label, fixture counts, case ID, and data source | Counts computed from bundled synthetic evidence |
| `GET /api/modules` | Array of `{id, name, kind, status, description}` | Operational status is limited to dashboard-exposed features |
| `GET /api/evidence` | Module 05 `ForensicEvidence` JSON | Bundled synthetic fixture |
| `GET /api/ioctl/decode?code=...` | Decoded CTL_CODE fields, static findings, and disclaimer | `code` is decimal or 32-bit hex (`0x...`); malformed, duplicate, or overflow values return 400 |

Static routes are `GET /`, `GET /index.html`, `GET /styles.css`, and
`GET /app.js`. They are embedded at compile time. No filesystem path is derived
from the request URL.

Unsupported methods return 405. Unknown routes/assets return 404. Invalid Host
headers, malformed requests, unsupported transfer encodings, and GET request
bodies return 400. Headers are bounded; oversized headers return 431 and
requests that exceed the read deadline return 408. The server closes each
connection after one response and sends no permissive CORS headers.

The current UI uses `/api/health`, `/api/overview`, `/api/modules`, and
`/api/ioctl/decode`. The evidence endpoint is available for future UI use; no
claim is made that an evidence-analysis job is being run by the dashboard.
