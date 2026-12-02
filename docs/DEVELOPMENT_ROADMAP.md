# Development Roadmap

## Phase 0 — Research and specification
- Audit exact upstream revisions, licences, dependencies and tests.
- Define the simulator boundary and team-control modes.
- Specify canonical match events, commands, snapshots and spatial trace requirements.
- Record reuse decisions and unresolved risks.

Exit criteria: architecture and data contracts reviewed before engine implementation.

## Phase 1 — Core match architecture
- Match lifecycle, clock, phases and ruleset configuration.
- Team, player, ball and match state.
- Seeded random-number generator with documented algorithm.
- Canonical event ledger and ordered manager command log.
- Snapshots, serialization and replay validation.
- Headless simulation runner.

Exit criteria: deterministic test fixtures can initialise and advance a match state; no frontend required.

## Phase 2 — Spatial and player model
- Pitch coordinates in metres, pitch dimensions and attack direction.
- Player attributes, positions, roles, condition and workload.
- Player position, velocity, facing, movement intent and current action.
- Team shape, role slots, support relationships and defensive coverage.
- Ball position, height, velocity and carrier.
- Spatial queries: distance, pressure, passing lanes, space and pitch control.

Exit criteria: 22 players and the ball can be represented and updated in headless tests.

## Phase 3 — Possession and action resolution
- Possession lifecycle and transitions.
- Receiving, passing, through balls, carrying and dribbling.
- Tackling, interceptions, blocks and clearances.
- Crossing, shooting, heading and goalkeeper actions.
- Action choice separated from action execution.
- Event and spatial trace capture.

Exit criteria: complete possession sequences can be simulated without scripted score generation.

## Phase 4 — Tactical intelligence
- Formations as starting structures, not fixed coordinates.
- Attacking and defensive team shapes.
- Roles, duties and individual instructions.
- Build-up, pressing, counterpress, counterattack and transitions.
- Width, tempo, directness, line height and compactness.
- Off-ball runs, cover shadows, overloads and space occupation.

Exit criteria: tactical changes create measurable behavioural differences.

## Phase 5 — Football rules
- Offside at the moment a teammate plays/touches the ball.
- Fouls, advantage, cards and dismissals.
- Throw-ins, corners, free kicks, goal kicks and penalties.
- Injuries, stoppage time, half-time and full-time.
- Extra time and shootouts where the competition requires them.
- Configurable competition substitution rules.

Exit criteria: rule-focused scenario tests pass.

## Phase 6 — Manager control and opposition AI
- Human and AI manager controller interface for each team.
- Human vs AI, AI vs Human, Human vs Human and AI vs AI.
- Mid-match control handoff.
- Validated, ordered tactical and personnel commands.
- Substitutions at legal stoppages.
- AI manager evaluation, substitution logic and tactical adaptation.
- Tactical transition periods and hysteresis.

Exit criteria: all control modes work against the same match engine.

## Phase 7 — Text match centre
- Live clock, score and phase.
- Event-driven commentary.
- Live and post-match statistics.
- Player ratings and match reports.
- Tactical panel, player roles and substitution interface.
- Pause/resume and manager command workflow.

Exit criteria: a complete match can be managed and followed without 3D.

## Phase 8 — Statistical calibration
- Batch simulation runner for thousands of headless matches.
- Compare goal, shot, possession, passing and card distributions.
- Test tactical matchups and player attribute sensitivity.
- Test fatigue, substitutions, home advantage and score effects.
- Detect exploit strategies and unrealistic oscillation.
- Version and document calibration datasets and parameters.

Exit criteria: benchmark suite produces reproducible reports and no major known distribution failures.

## Phase 9 — Highlight selection and reconstruction data
- Highlight importance scoring.
- Related-event grouping into coherent sequences.
- Pre-event and post-event trace windows.
- Player and ball trajectory capture.
- Provenance links to canonical events.
- Duplicate and low-value clip suppression.

Exit criteria: a completed match produces a validated highlight playlist and sufficient spatial data for reconstruction.

## Phase 10 — 3D highlights
- Stadium and pitch.
- Player and ball models.
- Animation state machine and blending.
- Movement steering, turning and collision avoidance.
- Shot, save, tackle, set-piece and offside presentations.
- Camera and replay controls.
- Validation against canonical outcomes.

Exit criteria: rendered clips match the authoritative event history and cannot mutate match state.

## Cross-cutting requirements
- Both teams always use the same simulation rules.
- AI vs AI is available for automated balancing.
- Every match is seedable and replayable from persisted events.
- Match engine runs headlessly without rendering.
- Renderer is read-only with respect to canonical match data.
- Unit, scenario, statistical and replay tests are required throughout development.
