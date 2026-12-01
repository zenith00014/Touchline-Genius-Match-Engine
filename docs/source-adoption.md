# Source adoption and licensing

The match engine is built around the OpenFootManager live-match engine, pinned to commit `e128a84b058700b358404526cac176d15778f222`. OFM is GPL-3.0; this repository is also GPL-3.0-or-later. The upstream engine is consumed as a pinned Rust dependency rather than copied file-by-file, retaining its original repository history and notices.

## Sources reviewed

- **OpenFootManager** — primary executable match engine. Its live path provides minute-by-minute action resolution, match phases, fatigue, substitutions, tactical commands, extra time, shootouts, events, and reports. The instant engine is not the multiplayer match path.
- **Footy** — MIT-licensed full-stack football simulation/replay project. Its core simulation relies on Google Research Football and TiKick (Apache-2.0). It is Python/GRF-oriented, so its trajectory-archive and deterministic-artifact patterns are references for later work; its simulator is not merged into the Rust authoritative engine.
- **FootballEngine** — GPL-3.0 F#/.NET simulation. Its match-state, physics, and replay concepts are useful references, but its runtime and data model are not directly compatible with this Rust engine. No source files are copied in this integration.
- **Open Clutch XI, PitchSide, soccerviewer, and PitchLine 3D** — excluded from this match-engine-only phase. They are presentation/replay viewers, not the authoritative match simulator.

## Integration boundary

OFM decides all football outcomes. The adapter translates OFM events into Touchline's versioned canonical event/replay schema. It does not run a second simulation, synthesize new goals, or change match state. Pitch coordinates derived from OFM's five zones are coarse placeholders, not player tracking.
