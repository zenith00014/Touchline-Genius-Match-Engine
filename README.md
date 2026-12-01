# Touchline Genius Match Engine

A server-authoritative football match engine designed for multiplayer management football.

## Core rule

There is one authoritative match simulation. The engine emits a canonical ordered event timeline. Commentary, analytics, 2D and future 3D playback consume that timeline; none independently simulates or changes match outcomes.

## Workspace

- `crates/match-core`: versioned match records, canonical events, timeline validation and replay envelope.
- `crates/ofm-adapter`: adapter around the pinned OpenFootManager live-match engine.
- `crates/commentary`: deterministic text rendering from canonical events.
- `crates/spatial`: presentation-only event cues. It is not part of the authoritative simulator.

## Match engine status

The first executable engine integration uses OFM's **live** match path, not its instant score generator. The adapter pins OFM to commit `e128a84b058700b358404526cac176d15778f222`, seeds a ChaCha12 random stream, accepts OFM match commands, and translates its minute events into Touchline's canonical event and replay schema.

The adapter currently maps OFM's five pitch zones to coarse normalized locations. It does not yet provide player tracking, physics, or 22-player spatial snapshots. Those are not required for the match engine milestone.

## Determinism and replay

A replay stores the seed, engine commit identity, ruleset version, initial inputs, ordered manager commands, canonical events and snapshots. Re-simulation is only verified when the exact engine revision, PRNG implementation, inputs and command order reproduce the stored result. Persisted events remain the source of truth for playback.

## Sources and licences

See [source adoption and licensing](docs/source-adoption.md). OFM is GPL-3.0 and this project is GPL-3.0-or-later. Other reviewed projects are referenced only where their code is not directly compatible with this Rust engine or falls outside the current match-engine scope.

## Development

Requires a stable Rust toolchain.

```sh
cargo test --workspace
```

The Rust build and tests have not yet been verified for the OFM adapter branch.
