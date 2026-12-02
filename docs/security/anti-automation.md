# Bot and automated-abuse defence

## Objective

Reduce abusive automation without claiming that every bot can be detected or that legitimate users can be challenged without friction. Automated accessibility tools and assistive technologies must not be indiscriminately blocked.

## Layered controls

### Edge layer
- Use a managed WAF and DDoS protection at the edge.
- Apply coarse IP/network rate limits and request-size limits.
- Add adaptive bot challenges to suspicious flows such as signup, login, password reset, and high-volume public endpoints.
- Use reputation signals as risk indicators, not as the sole reason to block a user.

### Application layer
- Rate-limit by account, session, IP, endpoint, and action cost.
- Enforce quotas for expensive simulations and match creation.
- Require email verification or equivalent proof for account actions where appropriate.
- Throttle repeated failed authentication and password-reset attempts.
- Use idempotency keys for retryable state-changing requests.
- Add abuse reporting and controlled temporary restrictions.

### Game-integrity layer
- Validate every command against server-owned match state.
- Enforce legal timing, player eligibility, substitution limits, and action ranges in the engine/API.
- Reject client-supplied scores, result events, seeds, and authoritative attributes.
- Detect impossible action frequency and repeated malformed requests.
- Keep audit trails for administrator actions and suspected tampering.

## Challenge-provider integration

A service such as Cloudflare Turnstile may be evaluated for selected high-risk actions. If used:
- Verify challenge tokens on the server with the provider's verification endpoint.
- Keep the verification secret server-side.
- Treat a challenge result as one risk signal, not authentication.
- Apply challenges selectively and provide accessible alternatives when a legitimate user cannot complete them.
- Monitor false positives and challenge completion rates.

## Privacy and fairness

Avoid invasive fingerprinting by default. Define retention periods for security telemetry, restrict staff access, and collect only signals needed to mitigate abuse. Do not permanently ban users solely on an opaque automated score without a review or appeal path.

## Operational response

Alert on unusual spikes, repeated account failures, high-cost endpoint abuse, suspicious match-control patterns, and administrative anomalies. Document escalation, temporary mitigation, evidence preservation, and recovery procedures.
