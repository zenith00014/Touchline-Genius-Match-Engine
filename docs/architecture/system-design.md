# System design

## Purpose

Define durable boundaries for a deterministic football simulator and the future Vercel-hosted playable web game.

## Logical components

### 1. Domain and simulation core
The Rust library owns football rules, match state transitions, action resolution, scoring, seeded randomness, and the canonical event stream. It has no network, database, UI, or provider dependency.

### 2. Application/API boundary
The API authenticates callers, authorizes actions, validates input, applies quotas, and translates requests into engine commands. It must not implement a second source of football rules.

### 3. Web client
The browser renders authorised match views and sends commands. It is an untrusted presentation layer. All client values can be modified.

### 4. State and event consumers
Commentary, statistics, replay, match reports, and visual highlights consume canonical events or validated snapshots. They cannot mutate past outcomes.

### 5. Hosting and infrastructure
Vercel is the target for the web application and compatible request handlers. The engine runtime and match-state strategy must be selected after checking current deployment constraints. A request-scoped serverless process must not be assumed to preserve in-memory state between requests.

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
- The engine validates whether a command is legal in the current state.
- The engine creates events and updates the score atomically.
- The client can request an action but cannot claim it succeeded.
- Replays and statistics are derived from the event stream.
- Random seeds and internal state are not trusted when supplied by an ordinary client.

## State and concurrency

When live multiplayer or multiple controllers are added, use an explicit concurrency strategy: match version numbers, optimistic concurrency or a single-writer queue, idempotency keys, and deterministic command ordering. Do not rely on process-local memory as durable match storage in a horizontally scaled or serverless deployment.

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
