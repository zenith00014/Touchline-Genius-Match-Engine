# Latest ten agent-branch integration register

**Audit date:** 3 December 2026  
**Canonical branch:** `main`  
**Scope:** The ten latest component-agent branches only. No other historical, coordinator, rebuild, or dependency-update branches are included in this register.

## Branch results

| Agent | Component branch | Latest head (short SHA) | Commits ahead of main at audit | Result |
|---|---|---:|---:|---|
| A1 | `feature/pitch-geometry` | `edc67a1b76` | 12 | Integrated |
| A2 | `feature/ball-state` | `e9cbc36e90` | 5 | Integrated |
| A3 | `feature/possession-model` | `01730abab8` | 21 | Integrated |
| A4 | `feature/player-match-state` | `2d49467fef` | 21 | Integrated |
| A5 | `feature/tactical-positioning` | `dd25624e12` | 12 | Integrated |
| A6 | `feature/fatigue-system` | `7e3c691be3` | 0 | No feature implementation found |
| A7 | `feature/pass-resolution` | `1b6428dde0` | 5 | Integrated |
| A8 | `feature/carry-resolution` | `a2df23be89` | 14 | Integrated |
| A9 | `feature/shot-resolution` | `549a6152e9` | 5 | Integrated |
| A10 | `feature/goalkeeper-behaviour` | `083193802f` | 5 | Integrated |

Nine branches contained component implementation and regression coverage. The fatigue branch had no feature commits or implementation to integrate; fatigue and stamina remain planned work.

The listed ahead counts are each branch's commit count relative to `main` at the time of the audit. Counts may overlap across branches and must not be interpreted as unique commits.

## Integration decisions

The nine implemented components are present in `main` under the shared Rust module tree. They were not blindly copied from their latest branch snapshots: the merged code retains shared pitch constants/types, public crate module usage, stronger goalkeeper goal-mouth validation, correct adjacent-floating-point boundary tests, borrow-safe carry tests, and strict Clippy compliance.

The follow-up runtime integration was merged to `main` in commit `48022e329474b60e1f32b8157e936bfe0f6a9f21`. It adds:

- A match-local aggregate that initializes both starting elevens from tactical target positions.
- Owned ball, possession, and player snapshots with cross-module roster and team/player identity validation.
- Guarded possession-controller assignment and ball last-touch validation.
- Validated substitutions with outgoing-player retention and controller checks.
- Possession elapsed-time advancement synchronized with the match-session clock.
- Cross-team related-player validation for events such as tackles.
- Checked goal-score arithmetic that rejects overflow before writing a goal event or changing the score.

Action resolvers remain pure deterministic calculations. A complete simulation tick, legal action dispatcher, physical movement/ball physics, and atomic application of action results plus event writes are still required.

## Verification

The successful GitHub Actions run for the runtime integration passed all required steps:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo audit --deny warnings`

The workspace test run reported **207 passed, 0 failed**.

## Current development rule

Use `main` as the canonical integrated source. The component branches have served their integration purpose; do not replace the integrated `main` files with branch snapshots without first comparing behaviour, tests, shared contracts, and CI results. Development is owner-directed; no autonomous agent roster or per-agent chat-log workflow is active.
