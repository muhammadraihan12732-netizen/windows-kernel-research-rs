# Security Model

## Trust boundaries

- The HTTP listener binds only to `127.0.0.1:8787`; it is not a remote
  administration interface.
- The server accepts only loopback Host values, GET requests, and known
  allowlisted static assets.
- Request lines and headers are bounded. GET bodies and transfer encodings are
  rejected. Responses include a restrictive Content Security Policy,
  `X-Content-Type-Options`, `X-Frame-Options`, and `Referrer-Policy`.
- The GUI has no external font, analytics, or tracking requests.
- The evidence shown by the dashboard is a bundled synthetic training fixture.
  It is not collected from the current host.
- IOCTL decoding is static. No device handle is opened, and no IOCTL is sent.
- The dashboard does not load drivers, read or write kernel memory, hash
  arbitrary files, browse the filesystem, or invoke shell commands.

## Limitations

Loopback binding reduces remote exposure but does not authenticate local users
or defend against malicious software already running as the same user. The
service is a local research dashboard, not an EDR product or a hardened
multi-user web service. Heuristic results are indicators for analyst review,
not proof that a driver is vulnerable or malicious.
