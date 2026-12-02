# Vercel infrastructure (planned)

Vercel is the intended hosting platform for the playable web experience. No Vercel project, deployment, domain, or production environment is configured by this repository change.

Keep deployment configuration in this boundary and keep the Rust simulation crate independent from provider-specific SDKs.

Before choosing the runtime topology, verify the current supported runtimes, execution limits, payload limits, timeout behaviour, and native-binary compatibility for the exact Vercel product being used. The browser application and compatible API adapters may be deployed on Vercel; the authoritative Rust engine must run in a runtime that can execute it reliably and preserve or explicitly externalise match state.

Required environment separation:
- Development
- Preview / staging
- Production

Use separate credentials for each environment. Never commit environment files or secret values. See [Vercel deployment plan](../../docs/operations/vercel-deployment.md).
