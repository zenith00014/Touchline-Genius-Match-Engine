# Production security checklist

Use this as a release gate. Mark an item complete only after configuration and behaviour have been verified.

## Repository and supply chain
- [ ] Repository visibility set to Private while source is proprietary.
- [ ] `main` protected by a ruleset or branch protection.
- [ ] Pull requests and required successful CI checks enforced.
- [ ] Force pushes and branch deletion blocked for `main`.
- [ ] Collaborators, deploy keys, GitHub Apps, and tokens reviewed.
- [ ] Secret scanning and push protection enabled where available.
- [ ] Dependabot alerts and update PRs reviewed.
- [ ] CI actions and third-party dependencies reviewed and pinned where practical.

## Identity and access
- [ ] Secure authentication and password hashing implemented.
- [ ] MFA enabled for administrators and deployment owners.
- [ ] Sessions are short-lived, revocable, and protected.
- [ ] Authorization is checked on every endpoint and object.
- [ ] Admin functions are separated and audited.

## API and browser
- [ ] Request schemas, lengths, ranges, and content types validated.
- [ ] Rate limits and cost quotas tested.
- [ ] CSRF protections applied where cookie authentication is used.
- [ ] XSS protections, output encoding, CSP, and security headers verified.
- [ ] CORS is restrictive and is not treated as an authorization control.
- [ ] Secrets and privileged logic are absent from client bundles and source maps.

## Game integrity
- [ ] Match state and result mutations occur only in the trusted engine.
- [ ] Client requests cannot set scores, seeds, events, or authoritative attributes.
- [ ] State transitions and legal action rules have negative tests.
- [ ] Retries and duplicate commands are idempotent or safely rejected.
- [ ] Concurrent controller actions have deterministic ordering.

## Bot and abuse mitigation
- [ ] Edge/WAF and DDoS protections configured.
- [ ] Account, session, IP, endpoint, and simulation quotas configured.
- [ ] Challenges applied adaptively on abuse-prone flows.
- [ ] Accessibility and false-positive handling tested.
- [ ] Abuse telemetry, alert thresholds, and escalation documented.

## Infrastructure and operations
- [ ] Preview and production environments are isolated.
- [ ] Secrets are managed outside source control and rotated.
- [ ] Logs and alerts avoid tokens, passwords, and unnecessary personal data.
- [ ] Backups and restore procedures tested.
- [ ] Dependency/security scanning runs continuously.
- [ ] Incident response and rollback procedures tested.
- [ ] Independent security review completed before broad public access.
