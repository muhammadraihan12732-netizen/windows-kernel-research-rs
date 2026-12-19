# GUI Guide

## Start

From the workspace root in PowerShell:

```powershell
cargo run -p lab-backend
```

Open `http://127.0.0.1:8787`. Do not open `gui/index.html` using `file://`;
assets and API requests are served by the Rust backend.

## Dashboard

- **Overview** shows counts derived from the bundled synthetic evidence.
- **Research modules** labels features as ready, review-only, or planned.
  Driver inventory and integrity are not exposed by this dashboard.
- **IOCTL workbench** accepts decimal or hexadecimal values. It decodes
  fields and static design heuristics; it never sends device requests.
- **Driver evidence** displays the driver records included in the synthetic
  fixture, not a live system inventory.
- **Integrity review** shows the fixture's hash and signature fields as
  unverified sample metadata. It does not compute hashes or establish trust.
- **Evidence snapshot** clearly identifies synthetic sample data and can export
  a JSON report marked with generation time, version, case ID, and demo source.
- **Forensics timeline** displays supplied process source/timestamp fields and
  leaves missing times explicitly unknown.
- **Activity log** records interactions in the current page session.
- **Recent decodes** are stored in browser local storage and can be cleared.

The refresh action retries the local API. A backend-disconnected state is shown
when requests fail. On narrow screens the navigation menu can be opened with
the menu button; keyboard focus indicators and reduced-motion preferences are
supported.
