# Security threat model

## Assets to protect

- Source code and unreleased simulation algorithms.
- Match state, seeds, results, event history, and player/team data.
- User credentials, sessions, account data, and personal information.
- Administrator privileges and deployment credentials.
- Restricted artwork, licensed data, and production assets.
- Availability and integrity of the game service.

## Adversaries and failure modes

- Unauthenticated internet users probing public endpoints.
- Automated bots, credential-stuffing tools, scrapers, and spam accounts.
- Malicious or compromised authenticated users.
- Users manipulating browser state or replaying requests.
- Vulnerable dependencies, compromised build actions, or leaked CI secrets.
- Misconfigured storage, deployment settings, DNS, or access policies.
- Insider error or accidental publication of private material.

## Principal threats and controls

| Threat | Primary controls |
|---|---|
| Source-code theft | Private repository, least-privilege access, protected branches; keep sensitive logic server-side |
| Credential theft | Secret manager, MFA, password hashing, short-lived sessions, rotation |
| Account takeover | Login throttling, breached-password controls, MFA options, anomaly detection |
| API abuse / scraping | WAF, rate limits, quotas, adaptive challenges, response minimisation |
| Match/result tampering | Server-authoritative engine, typed commands, state-machine validation |
| IDOR / privilege escalation | Object-level authorization on every request, deny by default |
| XSS / CSRF | Output encoding, CSP, secure cookies, anti-CSRF checks |
| Injection / SSRF | Strict input schemas, parameterised queries when storage exists, outbound network allow-lists |
| DDoS / resource exhaustion | Edge mitigation, request limits, concurrency caps, queue/backpressure strategy |
| Supply-chain compromise | Lockfile, dependency audit, Dependabot, reviewed CI actions, least-privilege workflows |
| Data loss | Encrypted backups, restore drills, retention policy |
| Secret leakage | Secret scanning, push protection, environment secrets, rotation procedure |

## Security assumptions

- The browser is fully controlled by the user.
- Network requests can be modified, replayed, delayed, duplicated, or reordered.
- IP addresses and browser fingerprints are weak signals, not identity.
- CAPTCHA or bot-challenge success is not proof that a user is benign.
- A private repository reduces casual exposure but does not replace access control, review, or secret management.
- Obfuscation and WebAssembly do not make client-delivered code confidential.

## Current exposure

GitHub reported the repository as public and the `main` branch as unprotected during review on 2 December 2026. These are account-level settings and remain outstanding until the owner changes and verifies them.

## Review cadence

Revisit this threat model whenever authentication, payments, multiplayer control, data storage, file uploads, admin tools, or third-party integrations are introduced. Reassess before public launch and after any security incident.
