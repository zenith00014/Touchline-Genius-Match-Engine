# Touchline Genius Match Engine

A database-independent football match simulation project written in Rust.

Touchline Genius is being built as a deterministic, event-driven football match engine. The engine will own the match state and produce the authoritative sequence of events. Commentary, statistics, visualisation, replay, and future 3D highlights will consume that event history; they will not decide or modify match outcomes.

> **Current development status:** foundational domain model and match lifecycle are implemented. Event-derived team statistics are being added in this revision. Full football gameplay (possession, movement, player decisions, passing, shooting, defending, goalkeeper behaviour, substitutions, and tactical AI) is not implemented yet.

## Project principles

1. **Simulation is authoritative.** Only the match engine changes the match state and determines outcomes.
2. **Event history is canonical.** A match is represented by an ordered event stream. Downstream systems derive their output from that stream.
3. **Reproducibility matters.** Every match owns a seeded pseudo-random generator. The same seed and same inputs are intended to reproduce the same simulation once gameplay resolution is implemented.
4. **Core remains independent.** The Rust library must not depend on a database, web server, UI, rendering engine, or external football data provider.
5. **Data is optional.** Real-world match data may later be used to calibrate and validate probability models. It will not be a runtime requirement.
6. **Build in verified layers.** Domain rules and invariants come before advanced player behaviour, tactical intelligence, and presentation.

## Current repository structure

```text
.
├── .github/
│   └── workflows/
│       └── ci.yml                 # Formatting and workspace test checks
├── crates/
│   ├── match-engine/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs             # Public library modules and exports
│   │       ├── engine.rs          # Match engine entry point / session creation
│   │       ├── event.rs           # Canonical match event types and pitch coordinates
│   │       ├── model.rs           # Players, attributes, teams, formations, tactics
│   │       ├── random.rs          # Match-local deterministic random generator
│   │       ├── session.rs         # Match state, clock, score, event validation
│   │       └── statistics.rs     # Statistics derived from canonical events
│   └── match-cli/
│       ├── Cargo.toml
│       └── src/
│           └── main.rs           # Runnable sample match setup
├── .gitignore
├── Cargo.toml                    # Rust workspace configuration
└── README.md
```

## Workspace crates

### `touchline-match-engine`

The reusable library. It owns football domain types, validates match setup, manages the match lifecycle, records events, and provides deterministic random-number generation. It is designed to be usable by a CLI today and other front ends or services later.

### `touchline-cli`

A small executable used to construct sample teams, create a match session, start it, and inspect the initial state. It is a development harness, not the intended final game interface.

## Domain model

### Identifiers

- `TeamId` identifies a team within a match.
- `PlayerId` identifies a player.
- A match rejects identical home and away team identifiers.

IDs are lightweight value types. They are not database primary keys and do not imply a persistence strategy.

### Players and attributes

A player currently contains an ID, name, shirt number, nominal position, technical/mental/physical/goalkeeping attributes, and condition.

The current attribute scale is **1–20**. Condition uses **0–100**. Validation rejects empty names, invalid shirt numbers, out-of-range condition, and invalid attributes.

The current model is intentionally compact. More detailed attributes (such as anticipation, aggression, work rate, balance, agility, crossing, heading, marking variants, and preferred foot) can be added when the action-resolution model defines how they are used.

### Teams, formations, and tactics

A team contains a squad, an ordered starting XI, and tactical settings.

Current validation requires:
- A non-empty team name.
- At least eleven squad members.
- Unique player IDs and shirt numbers within the squad.
- Exactly eleven unique starters, all belonging to the squad.
- Exactly one goalkeeper among the starting eleven.
- A formation with ten outfield places and at least one defender, midfielder, and forward.
- Tempo, width, and defensive-line values in the 1–20 range.

Current tactical dimensions are formation, mentality, passing style, pressing intensity, tempo, width, and defensive line. They are data structures at this stage; they do not yet influence simulated behaviour.

## Match lifecycle

A `MatchSession` owns:
- Match ID and home/away team snapshots.
- Status: scheduled, live, half-time, or full-time.
- Match clock and period.
- Score.
- Ordered event history.
- Initial random seed and match-local random generator.

The structural clock currently models a 45-minute first half and a 45-minute second half. Stoppage time, extra time, penalties, pauses, and gameplay-driven clock consumption are future work.

The lifecycle is:

1. Create a session after both teams pass validation.
2. Start the match; the home team receives the opening kick-off event.
3. Advance the first-half clock to minute 45 and enter half-time.
4. Resume; the away team receives the second-half kick-off event.
5. Advance to minute 90 and enter full-time.

The clock currently advances only when `advance_minute` is called. No player actions are generated automatically by the clock yet.

## Event model

A `MatchEvent` is an ordered record with a sequence number, minute, period, event type, optional team/player references, optional pitch positions, and optional detail text.

The initial event vocabulary includes kick-off, pass, carry, shot, goal, save, tackle, interception, foul, corner, offside, substitution, half-time, and full-time.

Event recording validates:
- The match is live.
- Any referenced team belongs to the match.
- The primary actor belongs to the event team.
- Any supplied coordinates lie inside the 105m × 68m pitch.
- A goal identifies a scoring team.

The event stream is intended to become the common source for match statistics, commentary, replay timelines, and visual highlights. Consumers should not independently invent match outcomes.

## Deterministic randomness

Each session stores its own `SplitMix64` generator and its original seed. This prevents one match's random calls from changing another match's random sequence.

The generator currently provides:
- `next_u64()`
- `range_u32(start, end_exclusive)`
- `chance(percent)`

When action resolution is implemented, random decisions should be made through the session's generator. Avoid thread-global randomness and hidden sources of entropy. Reproducibility also requires stable iteration/order and avoiding nondeterministic concurrency in outcome resolution.

## Statistics

Statistics are derived from recorded events, not maintained as a second independent source of match truth.

The current event-derived team counters cover actions represented by the current event vocabulary (for example passes, carries, shots, goals, saves, tackles, interceptions, fouls, corners, and offsides). These are deliberately basic event counts. Possession percentage, pass accuracy, expected goals, shot locations, player ratings, and other advanced metrics require richer and consistently attributed event data.

A statistic is only as meaningful as the event semantics behind it. Before adding a metric, define exactly which event(s) contribute and which team/player receives attribution.

## Coordinate system

The pitch uses metres:
- Length (x): 0–105.
- Width (y): 0–68.

The current coordinate type validates whether a point is on the pitch. Attack direction, team-relative coordinates, penalty-area geometry, goal locations, and spatial zones will be formalised as gameplay and spatial analysis are implemented.

## Build and run

Requirements:
- Rust stable toolchain.
- Cargo.

Run the sample executable:

```bash
cargo run --package touchline-cli
```

Run all workspace tests:

```bash
cargo test --workspace
```

Check formatting:

```bash
cargo fmt --all -- --check
```

Format the workspace:

```bash
cargo fmt --all
```

## Development roadmap

The roadmap is ordered by dependency. Later systems should build on verified earlier contracts.

### Stage 1 — Foundation (current)

- [x] Rust workspace and crate boundaries.
- [x] Core player, team, formation, and tactic structures.
- [x] Team and match setup validation.
- [x] Match lifecycle and structural clock.
- [x] Canonical event records.
- [x] Match-local seeded random generator.
- [x] Sample CLI.
- [x] Event-derived basic team statistics.
- [ ] Full CI verification on the active `main` branch.

### Stage 2 — Match state and ball model

- Ball position, height, velocity, and current controller.
- Team in possession and phase of play.
- Player on-pitch state, role, tactical position, and movement state.
- Attack direction and pitch geometry.
- Match-state invariants and transition tests.

### Stage 3 — Simulation loop

- Fixed simulation ticks or controlled action intervals.
- Decision context and candidate actions.
- Action selection and resolution.
- Passing, receiving, carrying, shooting, tackling, interception, clearance, and goalkeeper actions.
- Turnovers, restarts, fouls, offsides, and ball-out transitions.
- Clock advancement driven by simulation.

### Stage 4 — Player intelligence and tactics

- Attribute-weighted decisions.
- Role and position responsibilities.
- Team shape and support runs.
- Pressing, defensive lines, compactness, width, tempo, and passing risk.
- Fatigue, condition loss, injuries, and substitutions.
- AI manager decisions and in-match tactical changes.

### Stage 5 — Match output

- Complete event attribution and event detail payloads.
- Commentary generated from events.
- Player and team match statistics.
- Match reports and timeline queries.
- Replay-ready snapshots and deterministic event playback.

### Stage 6 — Calibration and validation

- Optional real-match datasets.
- Probability calibration and distribution checks.
- Validation against football benchmarks (goal rates, shot volumes, pass completion, possession patterns, cards, substitutions, and other metrics).
- Scenario testing and batch simulation.
- Regression fixtures with fixed teams and seeds.

### Stage 7 — Presentation integrations

- External UI or game client.
- Visual pitch and 2D/3D highlight reconstruction.
- Presentation systems consume engine output and cannot change match state.

## Testing strategy

Tests should cover three levels:

1. **Unit tests:** validation, probability helpers, geometry, action rules, and statistic derivation.
2. **Scenario tests:** known match situations such as kick-off, a completed pass, a turnover, a shot, a goal, a restart, and full-time.
3. **Determinism/regression tests:** identical input teams and seed produce identical event histories and final results.

As simulation complexity grows, add property-based tests for invariants such as one ball, one controller at most, valid player references, legal coordinates, score consistency, and valid match transitions.

## Non-goals for the current foundation

- No database or ORM.
- No network dependency.
- No live-data provider.
- No external match-statistics dataset.
- No rendering or 3D engine dependency.
- No claim that full football gameplay is already implemented.

These boundaries keep the match engine testable and portable. Persistence, data import, user interfaces, and visualisation can be added as separate adapters when their requirements are clear.

## Contribution rules

- Keep football rules and outcome resolution inside the engine crate.
- Keep CLI and future UI code outside the core simulation library.
- Validate inputs at public boundaries.
- Prefer typed domain concepts over loosely structured strings.
- Keep event history ordered and attributable.
- Route simulation randomness through the match session.
- Add tests with every new rule or state transition.
- Update this README when the implemented architecture or supported behaviour changes.
