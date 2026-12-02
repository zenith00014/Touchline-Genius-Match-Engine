## Summary
Describe the change and its purpose.

## Validation
- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] Added or updated tests for changed behaviour

## Security and architecture
- [ ] No secrets, credentials, private data, or restricted assets added
- [ ] External inputs are validated and authorization is enforced at the correct boundary
- [ ] No authoritative match outcome is calculated in the browser
- [ ] Threat model and architecture docs updated when trust boundaries change

## Deployment impact
Describe any environment variables, infrastructure, migration, or rollout changes. Do not include secret values.
