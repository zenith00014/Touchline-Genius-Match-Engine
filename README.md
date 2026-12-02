# Touchline Genius Match Engine

A new, database-independent football match engine.

## Current foundation

This repository starts with a standalone Rust workspace. The match engine owns the football domain model and match state; it does not require a database, network service, web application, or external football dataset.

The initial foundation includes:

- Player identities, positions, attributes, and condition.
- Team squads, starting elevens, and validation.
- Formation and team-tactic structures.
- Match lifecycle and canonical event records.
- Deterministic seeded random-number generation.
- A small command-line program that creates and starts a sample match.

## Workspace

- crates/match-engine — reusable simulation domain and engine library.
- crates/match-cli — local command-line entry point.

## Requirements

- Rust stable toolchain
- Cargo

## Run

    cargo run --package touchline-cli

## Test

    cargo test --workspace
    cargo fmt --all -- --check

## Current scope

This is the structural foundation, not a completed football simulator. Player decision-making, ball movement, action resolution, tactical AI, statistics, commentary, and 3D highlights will be implemented in later stages against these domain contracts.

There is deliberately no database integration at this stage. Sample data is created in code, and the engine can be exercised entirely in memory. Real-match datasets can be introduced later as optional calibration and validation inputs without making the core engine depend on them.

## Design boundaries

1. The engine is the authoritative source for match state and outcomes.
2. Match events are the canonical record consumed by statistics, commentary, replay, and highlights.
3. Simulation randomness is seeded so runs can be reproduced.
4. The core library remains independent of presentation and persistence layers.
5. External datasets are calibration inputs, not runtime requirements.
