# Touchline Genius

**A deterministic, server-authoritative football match simulation engine and future playable web game.**

Touchline Genius is being built as a modular Rust match engine with a planned web-game experience hosted through Vercel. The engine is the sole authority for football simulation, match state, scoring, and event generation. Web clients will submit validated commands and display server-produced state; they will never decide match outcomes.

> [!CAUTION]
> **Repository exposure:** GitHub reported this repository as **public** during the project review on 2 December 2026. Anyone can currently browse and clone its tracked source. This repository is not suitable for confidential source code until its owner changes visibility to **Private** in GitHub repository Settings. Changing visibility later cannot revoke copies already made. Do not commit secrets, private assets, credentials, or proprietary implementation details while it remains public.

## Project status

The current codebase is an early Rust foundation, not a complete football simulator or deployed game.

Implemented:
- Rust workspace with separate match-engine and CLI crates.
- Validated player, team, formation, tactics, match-session lifecycle, and canonical event models.
- Deterministic match-local randomness and event-derived team statistics.
- Shared 105 m × 68 m pitch geometry, zones/lanes, marked areas, goal/penalty bounds, and attacking-direction calculations.
- Validated 3D ball snapshots, movement-state consistency, and paired last-touch attribution.
- Possession phases, controller ownership, elapsed time, transition history, and historical roster provenance.
- Validated runtime player availability, movement direction, action, condition, and disciplinary state.
- Formation/tactics-based target positions for both attacking directions.
- Deterministic pass, carry, shot, and goalkeeper calculation modules with explicit inputs and regression coverage.
- **Integrated match runtime:** initializes both starting elevens from tactical targets, owns ball/possession/player snapshots, validates cross-module player/team identity, and supports validated substitutions.
- Match-session clock synchronizes with possession elapsed time; goal-score overflow is rejected before event/score mutation.
- CI-verified Rust workspace: formatting, strict Clippy, workspace tests, and dependency audit all pass.

Not implemented yet:
- A complete simulation tick, decision engine, and legal action-selection loop.
- Ball physics, player movement execution, fatigue/stamina, injuries, and full substitution/event orchestration.
- Receiving, tackling, interceptions, clearances, set pieces, restarts, fouls, offsides, and complete referee rules.
- Atomic application of every pass/carry/shot/save result to ball, players, possession, score, clock, and event stream.
- Full match-scenario replay, commentary and calibrated football probabilities.
- User accounts, authentication, API, database, browser client, production monitoring, or deployment.
- Real-life match-data import and statistical calibration.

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
│   ├── workflows/ci.yml
│   ├── dependabot.yml
│   └── PULL_REQUEST_TEMPLATE.md
├── apps/
│   ├── api/README.md
│   └── web/README.md
├── assets/README.md
├── crates/
│   ├── match-engine/
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── domain/
│   │   │   │   ├── ball.rs
│   │   │   │   ├── event.rs
│   │   │   │   ├── model.rs
│   │   │   │   ├── pitch.rs
│   │   │   │   ├── player_state.rs
│   │   │   │   ├── possession.rs
│   │   │   │   └── mod.rs
│   │   │   ├── simulation/
│   │   │   │   ├── actions/
│   │   │   │   │   ├── carry.rs
│   │   │   │   │   ├── goalkeeper.rs
│   │   │   │   │   ├── pass.rs
│   │   │   │   │   ├── shot.rs
│   │   │   │   │   └── mod.rs
│   │   │   │   ├── engine.rs
│   │   │   │   ├── positioning.rs
│   │   │   │   ├── random.rs
│   │   │   │   ├── runtime.rs
│   │   │   │   ├── session.rs
│   │   │   │   └── mod.rs
│   │   │   ├── analytics/
│   │   │   │   ├── statistics.rs
│   │   │   │   └── mod.rs
│   │   │   └── lib.rs
│   │   └── tests/
│   │       ├── ball_state.rs
│   │       ├── carry_resolution.rs
│   │       ├── goalkeeper_behaviour.rs
│   │       ├── pass_resolution.rs
│   │       ├── pitch_geometry.rs
│   │       ├── player_match_state.rs
│   │       ├── possession.rs
│   │       ├── shot_resolution.rs
│   │       └── tactical_positioning.rs
│   └── match-cli/
├── docs/
│   ├── architecture/system-design.md
│   ├── security/
│   └── operations/
├── infra/vercel/README.md
├── Cargo.lock
├── Cargo.toml
├── SECURITY.md
└── README.md
```

The `apps/`, `assets/`, and `infra/` documentation establishes future boundaries only. It does not represent deployed or implemented services.

## Rust workspace

### `touchline-match-engine`

The reusable simulation library. Its modules are separated by responsibility:

- `domain/`: player/team data, pitch geometry, validated ball snapshots, possession, runtime player state, and event contracts.
- `simulation/`: match session, deterministic randomness, tactical target positions, the match-local runtime aggregate, and pure action resolvers for passing, carrying, shooting, and goalkeeping.
- `analytics/`: statistics derived from the event stream.

`MatchRuntimeState` initializes the starting elevens from tactical targets and owns validated ball, possession, and player snapshots. `MatchSession` owns that aggregate and advances possession time with the match clock. Action resolvers remain deterministic calculations with explicit inputs and results; their outcomes are not yet dispatched and committed as complete match transactions. The public crate API exposes the modules; web frameworks, persistence, and presentation remain outside this crate.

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

## CI verification

The GitHub Actions workflow applies the same checks to changes proposed for `main`:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo audit`

A module or its regression tests are not considered verified merely because files exist or a feature branch reports completion. The integrated workspace must pass every required check before the simulation foundation is treated as validated.

## Development roadmap

### Phase 1 — Foundation and structure
- [x] Rust workspace and crate boundaries.
- [x] Domain models and validation.
- [x] Match lifecycle, event stream, and deterministic PRNG.
- [x] Basic event-derived statistics.
- [x] Modular source layout and architecture/security documentation.
- [x] Verify formatting, strict Clippy, workspace tests, and dependency audit in GitHub Actions.
- [ ] Make repository private and protect `main`.

### Phase 2 — Match-state model
- [x] Shared pitch dimensions, geometry, marked areas, zones, lanes, and attacking directions.
- [x] Validated ball-position, height, velocity, movement-state, and last-touch snapshot model.
- [x] Possession phases, controller attribution, elapsed duration, and transition history.
- [x] Runtime player availability, position, action, movement, condition, and card-state model.
- [x] Formation-based tactical target positions for both directions of attack.
- [x] Initialize both starting elevens and validate their runtime player states against the match roster.
- [x] Own ball, possession, and player snapshots in one match-local runtime aggregate.
- [x] Validate possession controllers, ball last-touch attribution, roster identity, and substitution state.
- [x] Synchronize possession elapsed time with the match-session clock.
- [ ] Execute physical player movement and apply tactical target positions over simulation time.

### Phase 3 — Match simulation
- [ ] Simulation ticks, decision context, and legal action selection.
- [x] Deterministic pass, carry, shot, and goalkeeper calculation modules.
- [x] Session-level possession updates, validated substitutions, match-clock synchronization, and score-overflow protection.
- [ ] Integrate receiving, tackling, interceptions, clearances, turnovers, restarts, fouls, offsides, and referee decisions.
- [ ] Dispatch action results and commit ball, player, possession, score, clock, and canonical events atomically.
- [ ] Add complete end-to-end match scenarios and reproducibility tests.

### Phase 4 — Football intelligence
- [x] Formation-derived target positions, phase and mentality adjustments, width, and defensive-line parameters.
- [ ] Attribute-weighted decision-making, role responsibilities, pressing, transitions, and tactical changes.
- [ ] Fatigue, stamina recovery/depletion, injuries, full substitution rules/event orchestration, and AI manager behaviour.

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

## Integrated match-engine components

| Component | Rust module | Current scope |
|---|---|---|
| Pitch geometry | `domain::pitch` | Standard 105 m × 68 m geometry, zones/lanes, marked areas, distance helpers, and attack direction |
| Ball snapshot | `domain::ball` | Validated 3D position/velocity, stationary/rolling/airborne consistency, and last-touch metadata; no physics simulation |
| Possession | `domain::possession` | Controlled/contested/loose/none phases, controller, duration, and transition history |
| Player match state | `domain::player_state` | Availability, movement direction, action, position, condition, and card-state invariants |
| Tactical positioning | `simulation::positioning` | Deterministic starting-position targets derived from formation and team tactics; targets are not actual player positions |
| Match runtime | `simulation::runtime` | Initializes both starting XIs, owns ball/possession/player snapshots, validates cross-module ownership, and supports validated substitutions |
| Passing | `simulation::actions::pass` | Pure deterministic pass outcome and midpoint interception approximation |
| Carrying | `simulation::actions::carry` | Pure deterministic carry/dribble outcomes with a 3 m static defender-proximity heuristic |
| Shooting | `simulation::actions::shot` | Pure deterministic shot geometry, probability, and outcome calculation |
| Goalkeeping | `simulation::actions::goalkeeper` | Pure deterministic save/catch/parry calculation with bounded shot and goal-mouth validation |

These modules are integrated into the Rust crate and have focused regression test files. The match session now owns a validated runtime aggregate and synchronizes possession time with its clock. This is still **not a complete simulation engine**: there is no simulation tick or decision loop, no physical ball/player movement, and no single coordinator that applies all action outcomes and writes their canonical events transactionally.

### Model limitations and integration responsibilities

- The ball height ceiling of 30 m is an input-sanity bound, not a physical trajectory rule. No velocity cap or ball-physics model is defined.
- Carry challenge eligibility uses a documented 3 m static distance from the carrier's starting position. It does not model defender movement, reach, body orientation, or an interception trajectory.
- Pass, carry, shot, and goalkeeper probabilities are deterministic heuristics, not calibrated real-world probabilities.
- The pass resolver carries receiver/team identifiers but does not itself validate them against live match rosters. The runtime provides the roster context; the future action coordinator must validate receiver eligibility and establish pressure inputs.
- Shot resolution receives shooter attributes and explicit rolls, not full match context. The future action coordinator must validate shooter availability, ball control, condition policy, and goalkeeper inputs.
- Goalkeeper resolution accepts shots directed at one of the two goal mouths. The future action coordinator must apply saves, rebounds, and possession changes to the runtime.
- Tactical output is a target layout. The runtime uses those targets to initialize starting positions, but physical movement over simulation time remains unimplemented.
- A substitution updates validated player runtime state, but recording the corresponding substitution event is still a separate caller responsibility; full event/state atomicity is not yet implemented.

## Development workflow

Development is owner-directed. The repository does not use an autonomous agent team, an Agent 11 coordinator, per-agent chat logs, or an autonomous branch-handoff protocol.

- Keep `main` as the canonical integration branch. Create a feature branch or pull request only when the project owner requests or approves that workflow.
- Keep football rules and authoritative state transitions inside the Rust engine. Keep API, web, persistence, and presentation in separate adapters.
- Validate external input at trust boundaries and preserve deterministic behaviour.
- Add focused regression tests for every rule, invariant, and state transition.
- Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` before treating a code change as verified.
- Never commit credentials, private keys, production data, or restricted assets.
- Update architecture and security documentation when a trust boundary changes.
- Do not describe planned controls as implemented until they are deployed and verified.

The earlier feature branches and coordination logs are retained only as Git history. They are not an active development workflow or a requirement for future work.
