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


## Autonomous match-engine agent team

The current implementation phase is divided among ten autonomous development agents. Each agent works on a separate feature branch created from the same approved `main` baseline, owns only its assigned source and test files, and submits work for independent review. Agents must not merge or integrate one another's changes.

| Agent | Responsibility | Feature branch | Owned source | Owned tests |
|---|---|---|---|---|
| A1 | Pitch geometry, zones, distances, coordinate validation, attacking directions | `feature/pitch-geometry` | `domain/pitch.rs` | `tests/pitch_geometry.rs` |
| A2 | Ball position, height, 3D velocity, movement state, last touch, validation | `feature/ball-state` | `domain/ball.rs` | `tests/ball_state.rs` |
| A3 | Possession team/player, possession phases, changes, duration, validation | `feature/possession-model` | `domain/possession.rs` | `tests/possession.rs` |
| A4 | Runtime player position, availability, action state, condition, transitions | `feature/player-match-state` | `domain/player_state.rs` | `tests/player_match_state.rs` |
| A5 | Formation-based target positions, phase, mentality, width, defensive line | `feature/tactical-positioning` | `simulation/positioning.rs` | `tests/tactical_positioning.rs` |
| A6 | Stamina depletion/recovery, workload costs, fatigue resistance, condition effects | `feature/fatigue-system` | `simulation/fatigue.rs` | `tests/fatigue.rs` |
| A7 | Short/medium/long ground and aerial passes, accuracy, pressure, interception | `feature/pass-resolution` | `simulation/actions/pass.rs` | `tests/pass_resolution.rs` |
| A8 | Ball carrying and dribbling, defender pressure, dispossession, loose-ball outcomes | `feature/carry-resolution` | `simulation/actions/carry.rs` | `tests/carry_resolution.rs` |
| A9 | Shot distance/angle, shot types, accuracy, pressure, goals/saves/blocks/misses | `feature/shot-resolution` | `simulation/actions/shot.rs` | `tests/shot_resolution.rs` |
| A10 | Goalkeeper reactions, positioning, anticipation, saves, parries, catches, rebounds | `feature/goalkeeper-behaviour` | `simulation/actions/goalkeeper.rs` | `tests/goalkeeper_behaviour.rs` |

### Shared implementation contract

- Reuse existing `Player`, `PlayerId`, `TeamId`, and `Coordinates` types where applicable.
- Action resolvers are pure calculations: explicit inputs in, structured results out.
- Do not mutate `MatchSession`, modify event definitions, or record match statistics from these feature modules.
- Keep the engine database-free and independent of real-match datasets.
- All calculations must be deterministic. Any probability/random decision receives an explicit deterministic input; action modules must not create their own RNG.
- Document public calculations, units, assumptions, and validation rules.
- Add unit or integration tests for each implementation.
- Do not modify `main`, `lib.rs`, existing `mod.rs` files, `engine.rs`, `session.rs`, `Cargo.toml`, dependencies, shared interfaces, or another agent's owned files.
- Submit a concise report with changed files, tests and exact results, and known limitations.

### Agent 11 — Head coordinator and auditor

Agent 11 works from `feature/agent-11-head-coordinator`. It is the team's head agent, technical coordinator, task-prompting lead, and independent auditor. The project owner remains the final authority.

Agent 11 will:
1. Read the project README and all ten agent communication logs.
2. Prompt agents on the owner's behalf within the approved project scope.
3. Track progress, dependencies, questions, blockers, and completion reports.
4. Inspect actual code and test evidence rather than trusting self-reported completion.
5. Identify correctness, architecture, compatibility, determinism, validation, testing, and integration flaws.
6. Write precise audit findings and correction instructions to the responsible agent's log.
7. Re-audit corrections and mark work approved only after verification.
8. Coordinate the controlled integration sequence; it does not authorize agents to merge directly into `main`.

### Required read-and-report protocol

The persistent communication folder is on the head-agent branch:

```text
agent_chat/
├── A1.md
├── A2.md
├── A3.md
├── A4.md
├── A5.md
├── A6.md
├── A7.md
├── A8.md
├── A9.md
└── A10.md
```

Each file is an append-only communication log between one developer and Agent 11.

**Before starting or resuming every task, each agent must:**
1. Read the root `README.md` from `main`.
2. Check its own `agent_chat/A<n>.md` on `feature/agent-11-head-coordinator`.
3. Read and acknowledge the latest Agent 11 instruction in that log.
4. Only then begin or resume implementation on its own feature branch.

**After completing each task, each agent must:**
1. Run the relevant tests and record exact commands and results.
2. Check out `feature/agent-11-head-coordinator`.
3. Append a report to its own `agent_chat/A<n>.md`, including task/status, feature branch and commit SHA, files changed, implementation summary, tests/results, known limitations, and blockers.
4. Return to its own feature branch and wait for Agent 11's audit.
5. Read and acknowledge any audit findings, implement requested corrections on its own branch, and report back through the same log.

Agent 11 reads the logs, audits the actual branch implementation, and appends its review and next instructions to the corresponding log. All writers must coordinate sequential commits to the head-agent branch; never delete or rewrite earlier messages. This is a Git-based handoff process, not an always-running background chat service, so agents must explicitly check and update the files.

Audit statuses: `PENDING`, `IN PROGRESS`, `REVIEW REQUIRED`, `REVISION REQUIRED`, `APPROVED`, and `BLOCKED`.

See [Agent 11 operating instructions](https://github.com/zenith00014/Touchline-Genius-Match-Engine/blob/feature/agent-11-head-coordinator/AGENT_11.md) and the [head-agent communication folder](https://github.com/zenith00014/Touchline-Genius-Match-Engine/tree/feature/agent-11-head-coordinator/agent_chat).
