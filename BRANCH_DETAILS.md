# Branch and integration history

`main` is the canonical integration branch. The former autonomous agent workflow has ended; agent-specific feature branches and communication logs are retained only as historical Git records.

## 3 December 2026 — match-engine feature integration

The following completed feature files and their regression tests were incorporated into `main` in the integration commit dated 3 December 2026. Shared module exports were registered in `domain/mod.rs` and `simulation/mod.rs`; the new `simulation/actions/mod.rs` registers the action resolvers.

| Historical branch | Integrated work | Disposition |
|---|---|---|
| `feature/pitch-geometry` | Pitch geometry, zones, lanes, marked-area and attack-direction helpers; regression tests | Integrated; rustfmt corrections applied during integration |
| `feature/ball-state` | Validated ball position, height, velocity, movement state and last touch; regression tests | Integrated; 30 m ceiling remains a documented defensive sanity bound |
| `feature/possession-model` | Possession phase, controller, duration and transition history; regression tests | Integrated; legal football transition policy belongs to the future orchestrator; rustfmt corrections applied |
| `feature/player-match-state` | Runtime player match state and invariant tests | Integrated; movement vector is an unnormalised component vector and consumers must not assume unit magnitude |
| `feature/tactical-positioning` | Formation-based tactical target positions and regression tests | Integrated against the shared pitch direction, dimensions and lane contract |
| `feature/fatigue-system` | No unique implementation or tests existed on this branch | No feature integrated; fatigue remains planned |
| `feature/pass-resolution` | Deterministic pass resolver and regression tests | Integrated; receiver/team roster checks and pressure provenance remain orchestrator responsibilities |
| `feature/carry-resolution` | Deterministic carry/dribble resolver and regression tests | Integrated; 3 m proximity cutoff and coefficients remain provisional heuristics |
| `feature/shot-resolution` | Deterministic shot geometry/outcome resolver and regression tests | Integrated; match-context and shooter-state checks remain orchestrator responsibilities |
| `feature/goalkeeper-behaviour` | Deterministic goalkeeper save/catch/parry resolver and regression tests | Integrated with goal-centre, goal-mouth, and public geometry-input validation corrections |

The integration copies the owned source and test files into the current `main` tree; it does not import the historical branch commit ancestry. The original branch refs and their logs remain available for traceability.

## Other repository branches

| Branch | Disposition |
|---|---|
| `feature/agent-11-head-coordinator` | Retired; coordination instructions and append-only agent logs are historical only and are not required |
| `feature/match-engine-core` | Not integrated. It is a separate OpenFootManager-backed architecture with a GPL-3.0-only licensing declaration; do not adopt without an explicit architecture and licensing decision |
| `fresh/database-free-foundation` | No unique commits ahead of `main`; no additional work to integrate |
| `rebuild/clean-slate` | No unique commits ahead of `main`; no additional work to integrate |
| `dependabot/github_actions/actions/checkout-7` | Separate dependency-update PR #2; not part of the football-engine feature integration |

## Verification status

Feature-branch test counts describe authored regression coverage only; they are not evidence that the tests passed. The earlier A1 and A3 pull-request runs failed at the rustfmt check, so Clippy, workspace tests, and dependency auditing were skipped on those runs. Formatting was corrected as part of the integration. The integrated `main` commit must pass the repository's GitHub Actions workflow before the feature set is considered fully verified.

The 3 December integration includes code from nine feature branches. No fatigue implementation was available from the tenth branch.