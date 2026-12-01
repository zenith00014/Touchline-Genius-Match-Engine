# 3D match viewer decision

Status: Accepted
Decision: Use Open Clutch XI as the primary reference and candidate presentation layer.

Reference: https://github.com/chrisguindon/open-clutch-xi

## Why this is the best fit

Open Clutch XI has a documented, mature browser presentation stack:
- Three.js/WebGL2 renderer and a dedicated `MatchView`.
- A clear render-frame boundary: its renderer reads compact frame snapshots and interpolates between them.
- Rigged football characters, baked skeletal animation, procedural animation layers, kit rendering, stadium, crowd, cameras, effects and replay presentation.
- A fixed-step simulation/presentation split, headless tests and deterministic seeded behavior.

That makes its rendering architecture a closer fit than a generic Three.js football demo. The alternative FIFACHER is a useful visual reference for broadcast presentation and procedural stadium/player construction, but its match, physics and rendering modules are more tightly coupled for our integration needs.

## Integration boundary — mandatory

We are adopting the presentation architecture, not Open Clutch XI's football simulation.

Our Rust/OFM match engine remains the sole authority for:
- match clock, phases and score;
- player decisions and movement outcomes;
- passes, tackles, shots, saves, goals, fouls, cards and substitutions;
- player/team statistics and final result.

The browser viewer consumes a versioned stream of render snapshots and canonical match events. It may interpolate positions, pose character rigs, animate the ball, select cameras and render stadium effects. It must never run a second match simulation or feed presentation results back to the match engine.

## Required viewer protocol

A useful render snapshot must contain:
- match ID, schema version, sequence and simulation clock;
- ball position, orientation and velocity;
- all 22 player IDs, normalized/world positions, facing, velocity and presentation animation state;
- team identity, kit identity and goalkeeper designation;
- current match phase and score for HUD display.

Canonical events are delivered alongside snapshots and retain the exact match-core event sequence. Events trigger presentation cues such as pass, shot, save, goal, card, substitution and celebration. Snapshots control the actual displayed positions.

The existing OFM event model uses pitch zones rather than full player coordinates. Therefore a deterministic, presentation-only spatial adapter must create visual player positions and animation cues. These positions are explicitly non-authoritative and cannot affect the OFM simulation.

## Proposed implementation

1. Add a TypeScript viewer app using Three.js.
2. Port or adapt only the renderer-facing modules from Open Clutch XI: stadium, character rendering/animation, camera, effects, HUD and frame interpolation.
3. Replace its `Match`, `World`, player and ball simulation dependencies with our versioned viewer protocol.
4. Add an adapter that converts our replay snapshots and spatial frames into viewer frames.
5. Add replay playback from stored canonical events and snapshots; live playback uses the same protocol over WebSocket.
6. Test that rendering a replay cannot mutate event order, score, clock or player statistics.

## Licensing and provenance

Open Clutch XI identifies its code as EPL-2.0 and lists separate third-party asset licences in its NOTICE and asset documentation. Before copying or modifying source files or redistributing its bundled assets, preserve required notices and verify the applicable licence conditions for the specific files/assets. Prefer a clean adapter and documented attribution; do not copy assets without checking their individual licence.

## Alternatives reviewed

- **FIFACHER** (https://github.com/acherm/fifacher): strong procedural broadcast-style visual reference, seeded fixed-step runtime, but less suitable as the primary integration base because its match simulation and presentation are closely combined.
- **Open Clutch XI**: selected because its documented `Frame`/`MatchView` boundary and renderer modules give us the cleanest route to a view-only client.
