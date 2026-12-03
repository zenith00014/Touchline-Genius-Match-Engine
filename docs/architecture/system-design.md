# System design

## Purpose

Define durable boundaries for the deterministic football simulator and the future playable web game. The Rust workspace is database-independent and owns validated match state; the web/application boundary is not implemented yet.

## Logical components

### 1. Domain model

The domain layer defines teams, players, formations, tactics, pitch geometry, validated ball snapshots, possession history, player match state, and canonical event types.

### 2. Match runtime and session

`MatchRuntimeState` is the match-local aggregate for the active runtime. It initializes both starting elevens from formation/tactical target positions, owns the ball snapshot and possession tracker, stores player match states, and validates cross-component roster identity. Controlled possession and ball last-touch attribution must resolve to the appropriate team/player in the match roster.

`MatchSession` owns the runtime aggregate alongside match status, clock, score, seeded randomness, and the canonical event list. Advancing a match minute advances possession elapsed time by the same 60 seconds. Session-level checks validate event participants, accept opposing players as related participants for interactions such as tackles, and guard score overflow before an event is committed.

The runtime supports validated substitutions while retaining the outgoing player's runtime state. The caller must still record the substitution event separately; full transactional orchestration of substitutions and all match actions is future work.

### 3. Deterministic action resolvers

Passing, carrying, shooting, and goalkeeper modules are pure deterministic calculations with explicit inputs and results. They do not mutate the runtime or append events. This separation makes them individually testable, but the complete action coordinator has not yet been implemented.

### 4. Tactical positioning

The positioning module generates deterministic target locations from formation, phase, mentality, width, defensive-line settings, and attacking direction. The runtime uses these locations to initialize both starting elevens. Targets are not movement trajectories; player movement over simulation time is not implemented.

### 5. Analytics and event consumers

Statistics are derived from validated events. Commentary, replay, match reports, and visual highlights are future read-only consumers; they must not become a second authority for match outcomes.

### 6. Application/API boundary

The future API authenticates callers, authorizes commands, validates input, applies quotas, and translates requests into engine commands. It must not implement a second source of football rules.

### 7. Web client

The browser renders authorized match views and sends commands. It is an untrusted presentation layer; client values can be modified.

### 8. Hosting and infrastructure

Vercel is the target for the web application and compatible request handlers. The engine runtime and match-state persistence strategy must be selected after checking deployment constraints. A request-scoped serverless process must not be assumed to preserve in-memory match state between requests.

## Trust boundaries

| Boundary | Input | Required control |
|---|---|---|
| Browser → API | User-controlled requests | Authentication, authorization, schema validation, quotas |
| API → engine | Commands and match identifiers | Typed commands, legal-state checks, scoped match access |
| Engine → event consumers | Events and snapshots | Immutable/read-only contract, sequence validation |
| Runtime → storage | Match and account data | Least privilege, encryption, retention controls |
| CI → deployment | Build artefacts and secrets | Protected branch, reviewed changes, scoped credentials |

## Authority model

- A match has one authoritative state owner at any point in time.
- The runtime validates cross-component roster, controller, and ball-attribution invariants.
- The engine validates whether a command is legal in the current state.
- The engine creates events and updates the score atomically; score overflow must not leave a partially recorded event.
- Action resolvers calculate outcomes but do not mutate runtime state.
- The future action coordinator must apply state changes and canonical events transactionally.
- The client can request an action but cannot claim it succeeded.
- Replays and statistics are derived from the event stream.
- Random seeds and internal state are not trusted when supplied by an ordinary client.

## State and concurrency

When live multiplayer or multiple controllers are added, use an explicit concurrency strategy: match version numbers, optimistic concurrency or a single-writer queue, idempotency keys, and deterministic command ordering. Do not rely on process-local memory as durable match storage in a horizontally scaled or serverless deployment.

## Remaining simulation work

1. Implement a deterministic match tick and action-selection/decision context.
2. Add physical player movement and a time-step ball-physics model.
3. Connect receiving, tackling, interceptions, clearances, set pieces, fouls, offsides, restarts, and referee decisions.
4. Make each action transaction validate, apply ball/player/possession/score changes, and append canonical events atomically.
5. Implement fatigue, stamina recovery, injuries, full substitution rules/event recording, and tactical transitions.
6. Add full-match scenario tests and calibrate probability heuristics against appropriate data.

## Future integration sequence

1. Complete and validate the engine state model and simulation loop.
2. Define typed commands and read-only match/event DTOs.
3. Add the API boundary and authentication.
4. Select a persistence and match-runtime strategy.
5. Build the browser client.
6. Deploy to Vercel and validate runtime constraints.
7. Add security monitoring and load/abuse testing before public launch.

## Non-goals

No database, web framework, authentication provider, frontend framework, or match dataset is selected by this document.
