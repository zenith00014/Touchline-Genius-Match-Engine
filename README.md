# Touchline Genius

**A deterministic, server-authoritative football match simulation engine and future playable web game.**

Touchline Genius is being built as a modular Rust match engine with a planned web-game experience hosted through Vercel. The engine is the sole authority for football simulation, match state, scoring, and event generation. Web clients will submit validated commands and display server-produced state; they will never decide match outcomes.

> [!CAUTION]
> **Repository exposure:** GitHub reported this repository as **public** during the project review on 2 December 2026. Anyone can currently browse and clone its tracked source. This repository is not suitable for confidential source code until its owner changes visibility to **Private** in GitHub repository Settings. Changing visibility later cannot revoke copies already made. Do not commit secrets, private assets, credentials, or proprietary implementation details while it remains public.

## Project status

The current codebase is an early Rust foundation, not a complete football simulator or deployed game.

Implemented:
- Rust workspace with separate match-engine and CLI crates.
- Player, team, formation, and tactics data models with validation.
- Match session lifecycle, clock, score, and event history.
- Match-local deterministic random generator.
- Basic event-derived team statistics.
- Initial unit tests and a GitHub Actions workflow.

Not implemented yet:
- Ball physics, possession, movement, and the simulation loop.
- Player decision-making, action resolution, tactical AI, and goalkeeper behaviour.
- User accounts, authentication, API, database, or browser client.
- Bot mitigation, anti-cheat enforcement, production monitoring, or deployment.
- Real-life match-data import or calibration.

## Core design rules

1. **Server-authoritative simulation.** Only trusted server-side engine code can mutate a match or produce a final result.
2. **Client is untrusted.** Browser input is a request, never proof that an action or outcome is valid.
3. **Event stream is canonical.** Commentary, statistics, replay, and visualisation are derived from validated engine events.
4. **Deterministic by design.** Each match owns a seed and random generator. Stable inputs and execution order should reproduce the same result.
5. **Security in layers.** Authentication, authorization, rate limits, bot mitigation, validation, monitoring, and recovery complement one another.
6. **Engine stays portable.** The core Rust crate does not depend on a database, web framework, Vercel SDK, UI, or live football data.
7. **No false security claims.** No website can be guaranteed hackproof or completely bot-free. Controls must be tested and monitored.

## Repository layout

```text
.
├── .github/
│   ├── workflows/ci.yml           # Format, lint, tests, dependency audit
│   ├── dependabot.yml             # Dependency update automation
│   └── PULL_REQUEST_TEMPLATE.md
├── apps/
│   ├── api/README.md              # Planned authenticated game API boundary
│   └── web/README.md              # Planned browser game
├── assets/README.md               # Asset classification and handling rules
├── crates/
│   ├── match-engine/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── domain/
│   │       │   ├── event.rs       # Canonical event vocabulary and coordinates
│   │       │   ├── model.rs       # Players, teams, formations, tactics
│   │       │   └── mod.rs
│   │       ├── simulation/
│   │       │   ├── engine.rs      # Match engine entry point
│   │       │   ├── random.rs      # Match-local deterministic PRNG
│   │       │   ├── session.rs     # Match state, lifecycle, event validation
│   │       │   └── mod.rs
│   │       ├── analytics/
│   │       │   ├── statistics.rs  # Event-derived statistics
│   │       │   └── mod.rs
│   │       └── lib.rs             # Public library API
│   └── match-cli/                 # Local development harness
├── docs/
│   ├── architecture/system-design.md
│   ├── security/
│   │   ├── anti-automation.md
│   │   └── threat-model.md
│   └── operations/
│       ├── production-security-checklist.md
│       └── vercel-deployment.md
├── infra/vercel/README.md         # Deployment boundary and configuration notes
├── .gitignore
├── Cargo.lock
├── Cargo.toml
├── SECURITY.md
└── README.md
```

The `apps/`, `assets/`, and `infra/` documentation establishes future boundaries only. It does not represent deployed or implemented services.

## Rust workspace

### `touchline-match-engine`

The reusable simulation library. Its modules are separated by responsibility:

- `domain/`: football data types and event contracts.
- `simulation/`: match session, deterministic randomness, and simulation entry point.
- `analytics/`: statistics derived from the event stream.

The public crate API re-exports stable types from these internal modules. Web frameworks, persistence, and presentation must remain outside this crate.

### `touchline-cli`

A local harness for constructing sample teams and exercising the engine. It is not the game frontend or production API.

## Planned web-game architecture

```text
Browser game
    │ HTTPS: authenticated commands and read-only views
    ▼
API / application boundary
    │ authentication, authorization, rate limits, validation
    ▼
Trusted match-engine runtime
    │ authoritative state transitions and event generation
    ▼
Match state + canonical event stream
    │
    ├── live match view
    ├── commentary and statistics
    ├── replay timeline
    └── future 2D/3D presentation
```

Vercel is the intended hosting platform for the playable web experience. The frontend and API adapter will use deployment primitives supported by the selected Vercel runtime. The Rust engine will remain portable; its final runtime placement must be validated before production. Do not assume that a long-running Rust process, persistent in-memory match session, or arbitrary native binary is automatically suitable for a serverless deployment.

### Vercel deployment gate

**Vercel deployment is deferred until the football match simulator is fully implemented and demonstrably working.** Do not deploy the web game, API, or a partial simulator to Vercel as an interim milestone. Before the first Vercel deployment, the match engine must have an integrated end-to-end simulation loop, functioning player and ball state, possession and tactical behaviour, core match actions and outcomes, match events and statistics, and deterministic automated tests covering complete match scenarios. The simulator must pass the project's required formatting, lint, and test checks and be reviewed as a coherent working system. Only then should we begin Vercel integration and deployment. This gate does not prevent local development or testing before that milestone.

See [System design](docs/architecture/system-design.md) and [Vercel deployment plan](docs/operations/vercel-deployment.md).

## Security architecture

Security is a design constraint at every trust boundary, not a single package or checkbox.

- **Repository and source:** private repository access, least-privilege collaborators, protected default branch, required CI checks, secret scanning, and reviewed changes.
- **Identity:** secure authentication, short-lived sessions, secure cookies, MFA for administrators, and role-based authorization.
- **API:** schema validation, authorization on every object/action, rate limiting, request-size limits, idempotency for sensitive commands, and safe error responses.
- **Browser:** treat all client state as modifiable; use a restrictive Content Security Policy, security headers, output encoding, and dependency controls.
- **Game integrity:** keep seeds and authoritative match state server-side; validate legal state transitions and action timing; never accept client-supplied scores or events as truth.
- **Bot and abuse defence:** combine edge/WAF controls, per-account and per-IP quotas, adaptive challenges, signup/login protections, and behavioural signals. Legitimate accessibility tools must not be indiscriminately blocked.
- **Operations:** logs without secrets, alerting, backups, incident procedures, dependency updates, and regular security testing.

Read [SECURITY.md](SECURITY.md), the [threat model](docs/security/threat-model.md), [anti-automation plan](docs/security/anti-automation.md), and [production checklist](docs/operations/production-security-checklist.md).

### Important security status

The current GitHub repository is public and its `main` branch was reported unprotected during the 2 December 2026 review. Repository visibility and branch protection are GitHub account settings and have **not** been changed by this code update. The owner must:
1. Change repository visibility to **Private** before adding confidential source or assets.
2. Enable branch protection or a repository ruleset for `main`.
3. Require pull requests and successful CI checks; block force pushes and branch deletion.
4. Enable secret scanning, push protection, and Dependabot security alerts where available.
5. Review collaborators, deploy keys, GitHub Apps, and Vercel access periodically.

## No database or real-match dataset yet

The engine is deliberately database-free. No database, ORM, external football feed, or real-life match dataset is required at this stage. Persistence and optional real-world statistical calibration will be introduced only after the simulation contracts are stable.

## Build and run

Requirements: stable Rust toolchain and Cargo.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --package touchline-cli
```

## Development roadmap

### Phase 1 — Foundation and structure
- [x] Rust workspace and crate boundaries.
- [x] Domain models and validation.
- [x] Match lifecycle, event stream, and deterministic PRNG.
- [x] Basic event-derived statistics.
- [x] Modular source layout and architecture/security documentation.
- [ ] Verify CI on GitHub Actions.
- [ ] Make repository private and protect `main`.

### Phase 2 — Match-state model
- Ball position, height, velocity, and controller.
- Possession, phase of play, player on-pitch state, and tactical positions.
- Attack direction, pitch geometry, and state invariants.

### Phase 3 — Match simulation
- Simulation ticks and decision context.
- Passing, receiving, carrying, shooting, tackling, interceptions, clearances, and goalkeeper actions.
- Turnovers, restarts, fouls, offsides, and clock integration.

### Phase 4 — Football intelligence
- Attribute-weighted decisions and role responsibilities.
- Team shape, pressing, transitions, and tactical changes.
- Fatigue, injuries, substitutions, and AI manager behaviour.

### Phase 5 — Match output
- Complete event attribution and richer event payloads.
- Commentary, match statistics, reports, and replay queries.
- Deterministic scenario and regression suites.

### Phase 6 — Security and service boundary
- Threat-modelled API, authentication, authorization, and audit trail.
- Abuse controls, bot mitigation, admin protections, and operational monitoring.
- Security testing before opening external access.

### Phase 7 — Web game and Vercel
- Browser match interface and tactical controls.
- API integration with the authoritative engine.
- Vercel deployment, environment separation, observability, and production hardening.

### Phase 8 — Calibration and presentation
- Optional real-match datasets and statistical validation.
- 2D/3D match presentation built from engine output, never as a source of game truth.

## Contribution and implementation rules

- Keep `main` as the default integration branch; do not create feature branches unless explicitly requested.
- **Branch tracking is mandatory:** create every approved new branch from the latest `main`, then immediately add it to [`BRANCH_DETAILS.md`](BRANCH_DETAILS.md). Keep its base `main` commit, purpose, creation date, latest sync with `main`, status, and merge/closure details up to date. Do not leave a branch undocumented.
- Keep simulation and football rules inside the Rust engine.
- Keep API, web, persistence, and presentation in separate adapters.
- Validate all external input at trust boundaries.
- Add tests for every rule, state transition, and security-sensitive behaviour.
- Never commit credentials, private keys, production data, or restricted assets.
- Update architecture and security documentation when a trust boundary changes.
- Do not describe planned controls as implemented until they are deployed and verified.

## Agent branch audit status — 2026-12-03

The table below records isolated work on feature branches. **None of the A1–A10 modules listed here is integrated into `main` as of this audit.** Their presence on a branch must not be reported as working functionality in the main workspace.

Audit baseline: `main` commit `7e3c691be35757f9b797834bfa9011acd755635e`.

| Agent / branch | Comparison with main | Files present on branch | Audit status |
|---|---:|---|---|
| A1 `feature/pitch-geometry` | 12 ahead / 7 behind | Pitch geometry + 21 tests | Revision required: PR #3 CI failed rustfmt; rerun all checks |
| A2 `feature/ball-state` | 5 ahead / 4 behind | Ball snapshot + 32 tests | Static review clear; 30 m ceiling requires owner confirmation; CI required |
| A3 `feature/possession-model` | 21 ahead / 7 behind | Possession model + 27 tests | Revision required: PR #4 CI failed rustfmt; orchestrator must enforce legal transitions |
| A4 `feature/player-match-state` | 21 ahead / 7 behind | Player runtime state + 25 tests | Static review clear; direction-vector semantics must be explicit; CI required |
| A5 `feature/tactical-positioning` | 12 ahead / 7 behind | Tactical positioning + 15 tests | Revision required: duplicate pitch/direction contracts with A1 |
| A6 `feature/fatigue-system` | Synced to main | No implementation yet | Unblocked; implementation pending |
| A7 `feature/pass-resolution` | 5 ahead / 7 behind | Pass resolver + 14 tests | Static review clear; receiver/team validation and pressure provenance belong at integration boundary; CI required |
| A8 `feature/carry-resolution` | 14 ahead / 4 behind | Carry resolver + 25 tests | Static review clear; 3 m challenge radius and coefficients are provisional heuristics; CI required |
| A9 `feature/shot-resolution` | 5 ahead / 7 behind | Shot resolver + 17 tests | Static review clear; shooter context/condition must be enforced by orchestrator; CI required |
| A10 `feature/goalkeeper-behaviour` | 5 ahead / 7 behind | Goalkeeper resolver + 11 tests | Revision required: validate goal-mouth/goal-side context and public geometry helper inputs |

Test counts above are authored test functions, **not executed test counts**. PR #3 (A1) run `46946682165` and PR #4 (A3) run `46947674659` both failed at `cargo fmt --all -- --check`; Clippy, workspace tests and dependency audit were skipped. No PR workflow run was found for A2, A4, A5, A7, A8, A9 or A10. The `main` CI workflow completed successfully for baseline commit `7e3c691be35757f9b797834bfa9011acd755635e` (run `46939287439`); that result validates main only, not the feature branches.

### Other repository branches

- `feature/match-engine-core` is a separate alternative architecture: it vendors OpenFootManager at a pinned upstream commit, adds an adapter/planning/replay stack, and changes the workspace. It is 34 commits ahead / 23 behind main and is not an A1–A10 feature. Its branch README states that the Rust build/workspace tests have not been verified. Its declared GPL-3.0-only licensing is a material product/legal decision; do not adopt or merge without explicit owner approval and a compatibility/licensing review.
- `fresh/database-free-foundation` and `rebuild/clean-slate` have zero unique commits ahead of main and are respectively 15 and 19 commits behind; no unique changes are available to integrate.
- `dependabot/github_actions/actions/checkout-7` contains a dependency update and has an associated Dependabot PR. Review its workflow compatibility and checks separately; it is not football-engine work.
- `feature/agent-11-head-coordinator` is a documentation/coordination branch and remains 7 commits behind main; its ahead count changes as audit logs are appended. Its updates are not merged into main.

### Integration gate

Do not merge feature branches based on test-file counts or static inspection alone. First resolve the A5/A1 shared pitch contract and A10 validation findings, obtain owner decisions on provisional physical bounds, run formatting/Clippy/targeted tests for every feature head, then run the full workspace suite on a controlled integration branch. The engine remains a structural match-session foundation until an integrated simulation loop is implemented. The current main CI success does not change that product status.
