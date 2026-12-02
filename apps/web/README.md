# Web game (planned)

This directory is reserved for the browser-based Touchline Genius game. No frontend framework or client application is implemented yet.

## Responsibilities
- Render match state, events, commentary, statistics, and tactical controls.
- Send explicit player/manager commands to the API.
- Display server-authoritative results.
- Keep presentation state separate from authoritative simulation state.

## Security rules
- Treat every browser value, request body, header, and local-storage value as attacker-controlled.
- Never include private engine algorithms, secret seeds, API credentials, signing keys, or privileged service tokens in client bundles.
- Do not calculate authoritative scores or match events in the browser.
- Apply output encoding, a restrictive Content Security Policy, safe dependency practices, and secure session handling.
- Use HTTPS and secure, HttpOnly, SameSite cookies for session credentials where cookie-based auth is selected.
- Do not rely on CORS as authentication or authorization.
- Do not store long-lived privileged tokens in local storage.

See [the system design](../../docs/architecture/system-design.md) and [production security checklist](../../docs/operations/production-security-checklist.md).
