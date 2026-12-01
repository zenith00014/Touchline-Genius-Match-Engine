# OpenFootManager live-engine integration

## Match lifecycle

The simulator is an authoritative quick-simulation engine. At match start it receives the complete fixture, two teams, lineups, benches, tactics, player attributes, competition rules and a deterministic seed. It runs to full-time as quickly as possible and produces a private, time-ordered MatchPlan.

The live match is then driven by a separate presentation clock. The match service releases events only when they become due. This makes the match feel live while avoiding a slow, frame-by-frame authoritative simulation.

## Baseline

Use the OFM live-match engine, not its instant-result simulator. Its live path models match phases, minute progression, fatigue, substitutions, stoppage time, extra time, shootouts and manager commands.

The vendored source snapshot is maintained under `vendor/ofm-engine`, with provenance and licensing recorded in `vendor/ofm-engine/UPSTREAM.md`. The adapter is responsible for:
1. Building OFM inputs from the authoritative fixture, teams, players and selected tactics.
2. Running the match to completion with a pinned engine revision and seeded PRNG.
3. Capturing every minute result, ordered event, score and phase transition.
4. Translating OFM event types/details into Touchline's canonical event schema.
5. Applying accepted manager commands at the correct simulation boundary when a new timeline revision is generated.
6. Persisting original inputs, seed, exact engine/ruleset revision, command history, canonical events and snapshots.

## Pre-simulation and live delivery

The full future timeline is private server-side data. Do not send the complete match plan to the client at kickoff. The scheduler publishes only due events and the current allowed snapshot, so users cannot inspect unreleased goals, cards, score changes or final results.

The 3D renderer, commentary and statistics consume the same released canonical events. The 3D layer may select key events for detailed scenes and simplify routine passages for presentation, but every event remains in the canonical record. Presentation selection must never change simulation outcomes or statistics.

## Manager commands and deterministic recalculation

A user can request a substitution, formation/role change or tactical change while the presentation clock is moving. The command processor validates the command, assigns a server sequence/idempotency key and schedules it at the next legal OFM minute/phase boundary. Half-time commands can apply before the second-half restart.

OFM's current live state is not exposed as a serializable state snapshot. The initial implementation therefore reconstructs state through deterministic replay:

1. Retain the original match input and seed.
2. Re-run from kickoff with all accepted commands replayed at their effective match times and in server sequence order.
3. Verify that all events and snapshots in the already-played prefix are identical to the active timeline through the command boundary.
4. If verification succeeds, retain the played prefix and atomically replace only the future schedule with a new timeline revision.
5. If verification fails, reject the change and keep the previous timeline active.

This avoids changing any event already released to the user and avoids depending on a fragile serialization of OFM's private internal state. It also gives us a measurable route to deterministic replay. Do not call the operation deterministic until repeat-run tests prove it for fixed engine revision, PRNG, inputs and commands.

## Event mapping

Map OFM events explicitly. Never infer a goal from a shot or infer a shot from a goal. Preserve the original OFM event type and detail payload in structured metadata when Touchline's public event enum is more general.

OFM currently emits minute-level timestamps and five pitch zones. Until upstream simulation provides finer timing or tracking, event times remain minute-resolution and zone-derived coordinates are approximate metadata, not observed player positions.

## Multiplayer boundary

The match service owns simulation, command validation, timeline revisions and persistence. Clients receive read-only due-event/timeline updates. Clients may submit manager commands but cannot apply them directly to the authoritative state. Commands for one match are serialized; stale revisions and duplicate requests are handled explicitly.

See match-flow.md for the full sequence, command semantics, privacy rules, live statistics and Vercel release gate.
