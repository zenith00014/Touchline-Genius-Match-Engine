# Vercel deployment plan

## Target

Vercel is the intended hosting platform for the playable web experience. This plan does not configure a Vercel project or deploy any application.

## Deployment boundaries

- Web frontend: deploy to Vercel.
- API adapter: use a Vercel-supported runtime and execution model.
- Rust match engine: keep as an independent library. Choose a runtime that can execute the engine within required limits. If the selected Vercel runtime cannot run the engine reliably, deploy the authoritative engine as a separately managed service and call it through an authenticated private API.
- Match state: use durable storage or a deliberately selected stateful service when the runtime is ephemeral or horizontally scaled. Do not depend on process memory surviving between invocations.

Validate current platform support before implementation. Specifically test runtime/language compatibility, native binary support, execution duration, memory, request/response size, concurrency, streaming, websocket needs, and regional behaviour.

## Environment separation

Maintain separate Development, Preview/Staging, and Production environments. Use separate secrets and service accounts. Never copy production credentials into preview builds.

## Deployment controls

- Restrict who can create or promote production deployments.
- Protect the default branch and require passing CI.
- Do not expose server environment variables to browser-prefixed/public variables.
- Use least-privilege tokens and rotate them.
- Protect preview deployments when they expose non-public functionality or data.
- Configure custom domains, HTTPS, security headers, and an appropriate Content Security Policy.
- Add rate limiting and WAF controls at the edge and application boundaries.
- Keep deployment logs free of credentials and personal data.
- Test rollback and incident procedures.

## Release sequence

1. Build and test the engine outside the browser.
2. Define API contracts and engine runtime packaging.
3. Deploy a private preview environment.
4. Test authentication, authorisation, abuse limits, and match integrity.
5. Run load and failure tests.
6. Review the production security checklist.
7. Promote only after controls and monitoring are verified.
