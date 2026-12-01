# Touchline Genius Match Engine

A server-authoritative football match engine for a multiplayer football management game.

## Match flow

Users select two teams, configure lineups and tactics, then start a quick authoritative simulation. The simulator produces a private timestamped match plan. A separate presentation clock releases events as the match plays, feeding live statistics, commentary and eventually the 3D renderer.

Users can change tactics or make substitutions during the match. Each accepted command triggers deterministic recalculation from the original inputs and seed with the ordered command history. The played event prefix is verified and locked; only the future schedule may be replaced.

The full design is documented in [docs/match-flow.md](docs/match-flow.md).

## Core rule

There is one authoritative simulation. The canonical event timeline is the source of truth for score, stats, commentary and presentation. The renderer may stage scenes, movement and animation but cannot decide or alter football outcomes.

## Workspace

- `crates/match-core`: versioned match records, canonical events, timeline validation and replay envelope.
- `crates/ofm-adapter`: adapter around the pinned, locally vendored OpenFootManager live-match engine source.
- `crates/commentary`: deterministic text rendering from released canonical events.
- `crates/spatial`: presentation-only event cues. It is not an authoritative simulator.

## Current implementation status

The vendored OFM live-match engine source is pinned to upstream commit `e128a84b058700b358404526cac176d15778f222`, seeds a ChaCha12 random stream and translates OFM events into Touchline's canonical event/replay schema.

The adapter now includes full-match pre-simulation, scheduled OFM command replay, deterministic event IDs, played-event and snapshot prefix verification, and a presentation cursor that releases only due events. The live web service, persistent match scheduler, multiplayer command authorization and atomic database timeline swap remain integration work. OFM's five pitch zones also provide only coarse ball-location metadata; they are not 22-player tracking.

## Determinism and replay

A replay stores the seed, engine commit identity, ruleset version, initial inputs, ordered manager commands, canonical events and snapshots. Persisted events remain the playback source of truth. Re-simulation is considered verified only when tests reproduce identical played prefixes for fixed engine version, PRNG, inputs and command ordering.

## Sources and licences

See [docs/source-adoption.md](docs/source-adoption.md). OFM and this combined project are distributed under GPL-3.0-only. Additional source decisions are documented there.

## Development

Requires a stable Rust toolchain.

```sh
cargo test --workspace
```

The Rust build and workspace tests have not yet been verified for the OFM adapter branch.

## Showcase deployment

The Vercel showcase is intentionally not deployed during intermediate engine work. It will be published once the complete agreed web showcase exists, passes its checks and is tied to one reviewed release commit. See the release gate in [docs/match-flow.md](docs/match-flow.md).
