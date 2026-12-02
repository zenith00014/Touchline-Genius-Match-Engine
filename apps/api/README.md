# Game API (planned)

This directory documents the future application/API boundary. No API server or authentication implementation exists yet.

## Responsibilities
- Authenticate users and establish sessions.
- Authorize every action against the current user, match, and role.
- Validate request schemas, state transitions, rate limits, and idempotency.
- Call the authoritative Rust match engine.
- Return only the state and event data the caller is permitted to see.

## Mandatory controls
- Deny by default; enforce authorization on every endpoint and object.
- Apply endpoint-specific rate limits and request-body size limits.
- Validate types, ranges, enums, ownership, and legal match state server-side.
- Never accept a client-provided score, final result, random seed, event history, or player attribute as authoritative.
- Use safe error messages; do not leak stack traces, secrets, internal identifiers, or infrastructure details.
- Protect state-changing cookie-authenticated requests against CSRF.
- Add audit records for administrative and high-impact operations.
- Keep secrets in a managed secret store or deployment environment, never in source control.

API technology and persistence are intentionally undecided. The core engine must remain independent from both.
