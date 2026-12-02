# Security Policy

## Current exposure status

As of the 2 December 2026 project review, this GitHub repository is **public**. Tracked source files can be viewed and cloned by anyone. Change repository visibility to **Private** in GitHub Settings before placing confidential code, unreleased intellectual property, private assets, or operational configuration here.

Changing a public repository to private does not recall copies, forks, archives, or downloads already obtained. If a credential has ever been committed, revoke and rotate it; deleting it from the latest commit is not sufficient.

## Reporting a vulnerability

Do not publish exploit details, credentials, personal data, or a working attack in a public issue.

Use GitHub's **Security → Report a vulnerability** private reporting flow when it is enabled for this repository. If that option is unavailable, contact the repository owner privately through GitHub and include:
- A concise description and affected component.
- Reproduction steps that do not access other users' data.
- Potential impact and any safe mitigation.
- A way to coordinate follow-up.

Do not conduct destructive testing, denial-of-service testing, or access data belonging to other users.

## Security commitments

The project intends to:
- Validate and authorize every external request.
- Keep authoritative match state and outcome logic server-side.
- Avoid secrets in source control and browser-delivered bundles.
- Apply least privilege to repository, deployment, and runtime credentials.
- Maintain dependency auditing, automated updates, and security regression tests.
- Log security-relevant activity without storing passwords, tokens, or unnecessary personal data.

These are project requirements, not a claim that every control is already implemented. See [the production security checklist](docs/operations/production-security-checklist.md).
