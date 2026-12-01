# Match execution and live recalculation

## Product flow

The match engine uses a pre-simulation and live-presentation model.

1. The manager selects two clubs and configures the starting XI, bench, formation, player roles, team instructions, match strategy and competition rules.
2. The server validates the complete match input and allocates a match ID, engine/ruleset version and deterministic random seed.
3. The authoritative simulator runs the match as quickly as possible to full-time. It produces a private, timestamped match plan: canonical events, score/phase/possession snapshots, and statistics inputs.
4. A match scheduler advances a separate presentation clock. At each event time it releases only the events that are now due.
5. Commentary and statistics consume the released canonical events. The 3D presentation layer receives due events and presentation data, selects the moments that warrant detailed scenes, and builds/interpolates the visual sequence.
6. The match session worker listens for manager commands while the presentation clock advances.
7. When an accepted command changes the match (substitution, formation, role or tactic), the engine regenerates the match plan with the same initial inputs and seed plus the ordered command history. It verifies the already-played prefix, then atomically replaces only the future schedule.
8. Playback continues from the same clock with a new timeline revision. Commentary and statistics continue from the same canonical stream.

The simulator finishes its calculation quickly; the match remains live for the duration of the presentation clock. Simulation time and presentation time are deliberately separate.

## Authority boundaries

- Match simulator: sole authority for football decisions and outcomes: possession, passes, tackles, fouls, shots, goals, discipline, injuries, substitutions and match result.
- Match scheduler: controls the visible match clock and releases due events. It does not alter results.
- 3D presentation: turns due simulator events into scenes, movement and animation. It may rank/cluster routine moments for presentation, but it cannot invent or change an event.
- Commentary: deterministic text generated from canonical events that have been released.
- Live statistics: derived from canonical events and simulator snapshots. No independent counters may drift from the match record.
- Command processor: validates and orders manager commands, then asks the simulator to rebuild the remaining timeline.

## Timeline model

The simulator's full result is stored privately on the server as a MatchPlan. It contains:

- Match ID, timeline revision, input/ruleset/engine versions and seed.
- Canonical events with stable event IDs, sequence, match-clock time, phase, type, side, actor IDs, location and structured details.
- Snapshots at stable simulation boundaries, including current score, possession and any state required to resume or verify the match.
- Command history with server-assigned sequence, accepted time, effective time, idempotency key and serialized command.
- Derived match/player statistics or enough source events to calculate them deterministically.

Events have a total order: (match_clock_seconds, event_order, sequence). Multiple events in one match minute must retain the simulator's original order; do not sort them alphabetically by event type or player.

The current OFM live engine emits minute-level results and five pitch zones. Until finer-grained timing is added upstream, event times are minute-resolution. Zone-to-coordinate mapping is approximate metadata, not actual tracking data.

## Live playback and privacy

The server may know the full pre-simulated timeline, but clients must not receive unreleased future outcomes. The match service streams only events whose match-clock time is at or before the presentation clock, plus the current permitted snapshot. Future goals, cards, substitutions, final score and future commentary remain server-side.

The 3D layer receives the same released events as commentary/statistics. It does not receive a separate match result or independently predict the next action.

## Manager commands and recalculation

Commands are requests, not direct client-side state mutations. Examples include:

- Substitute one eligible player for another.
- Change formation or player role.
- Change play style or tactical dials.
- Change designated set-piece takers or captain where rules permit.

The command processor validates permissions, match phase, player eligibility, squad/substitution limits, sent-off status, command-specific constraints and the expected timeline revision. It assigns a monotonic sequence and idempotency key, then places the command at the next legal simulation boundary. Commands received during half-time can take effect before the second-half restart.

Commands are serialized per match. A stale revision is rejected or explicitly rebased; it is never silently applied against an unknown state. Duplicate idempotency keys return the original result instead of applying the command twice.

### Recalculation algorithm

1. Record the current presentation clock and the latest released event sequence.
2. Set the command's effective match time to the next legal OFM simulation boundary.
3. Re-run the original match input with the original seed and all accepted commands in effective-time/sequence order.
4. Compare the regenerated event prefix through the locked boundary with the currently committed timeline. The played prefix must match exactly in event identity, order, time, actor IDs, details and score snapshots.
5. If the prefix differs, reject the recalculation as a determinism/invariant failure; do not replace the active timeline.
6. If the prefix matches, atomically create the next timeline revision: retain the played prefix and replace only events/snapshots after the effective boundary.
7. Publish a timeline revision update, then stream newly due events from that revision.

This v1 approach reconstructs the simulator's internal state by deterministic replay from kickoff. It avoids depending on serialization of OFM's private in-memory state. Saved boundary snapshots make the locked prefix auditable and provide a future optimization path for true state restoration.

A command can never change a goal, card, injury, substitution or statistic that has already been released as part of the played prefix.

## Statistics and commentary

Statistics are calculated from the same canonical event log. For a recalculation, the played prefix remains unchanged; only future projected events are replaced. Public live statistics advance only as due events are released, not from unreleased events in the private pre-simulation.

Commentary is rendered from released events only. When a future timeline revision changes, already displayed commentary is retained and only future commentary is regenerated.

## 3D event selection

The 3D presentation layer receives all due canonical events, then selects scene detail by event importance. Goals, penalties, high-danger shots, saves, cards, injuries, substitutions and major set pieces receive priority scenes. Routine passes and movement support continuity and may be grouped into lower-detail sequences.

Event selection is a presentation decision only. A low-priority event may receive a shorter or simpler visual treatment, but it remains in the canonical event record and still contributes to statistics.

## Concurrency and recovery

- One authoritative command processor and one active timeline revision per match.
- Per-match command ordering; no last-write-wins updates.
- Recalculation is built off to the side and committed atomically only after prefix validation.
- If recalculation fails, the existing timeline continues unchanged and the command is reported as rejected.
- Persist the seed, exact initial inputs, engine/ruleset version, command log, revision history, canonical events and snapshots.
- A worker restart must restore the current presentation cursor and active timeline revision, then continue releasing events without replaying already released commentary or stats.

## Vercel showcase release gate

Vercel is for the web showcase/client, not the authoritative Rust match worker. The current engine repository is a Rust workspace and has no deployable web application yet. The showcase deployment is deferred until the complete agreed milestone exists and passes its checks.

Do not deploy partial commits or every intermediate code change. Once the complete web showcase is implemented, connect the correct repository/project, build and test the exact release commit, deploy that commit once, verify the live result, and share the URL. The existing Vercel project linked to Touchline_v2.0 must not be repointed or overwritten as part of this engine work.
