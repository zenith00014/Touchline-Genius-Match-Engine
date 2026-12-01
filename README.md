# Touchline Genius Match Engine

A server-authoritative football match simulation foundation designed to support:
- Classic minute-by-minute text commentary.
- Canonical event recording and replay.
- 2D match views.
- 3D playback driven by the exact same simulation output.

## Non-negotiable simulation rule

There is one match simulation. The engine emits a canonical, ordered timeline. Commentary, 2D views, analytics and 3D playback are consumers of that timeline; none may independently simulate or alter match outcomes.

The 3D layer may interpolate player movement and animate presentation between recorded events. It must not decide passes, tackles, shots, goals, cards or score changes.

## Workspace

- `crates/match-core`: versioned match records, event model, timeline validation and replay envelope.
- `crates/commentary`: deterministic text rendering from canonical events.
- `crates/spatial`: presentation-only spatial frames derived from canonical events.

## OFM integration

The intended simulation baseline is OpenFootManager's live-match engine. The integration adapter must preserve OFM's actual match rules and state transitions rather than replacing them with a second simulator. This first foundation deliberately isolates the public event/replay contracts; OFM source integration is the next implementation stage.

## Determinism and replay

A replay record stores the simulation seed, engine/build identity, ruleset version, initial inputs, ordered commands and canonical event stream. Re-simulation is only considered verified when the same engine version, PRNG behavior, inputs and command ordering reproduce the recorded output. Persisted events remain the source of truth for playback.

## Development

Requires a stable Rust toolchain.

```sh
cargo test --workspace
```

## Current status

Initial contracts and consumer adapters are being established. This is not yet a complete OFM-backed match simulator or a production 3D renderer.
