# Project Vision

## Product

Build a football management match simulator whose primary experience is a detailed, live text match centre. After the match simulation completes, a separate 3D highlights system reconstructs only selected important sequences.

The game is not a continuous 90-minute 3D football game.

## Non-negotiable architecture

1. There is exactly one authoritative football simulation.
2. The simulation owns all match outcomes, rules, player decisions, ball actions, score changes and statistics.
3. The simulation is spatially aware: it tracks all players and the ball on a pitch coordinate system, even when no 3D renderer is running.
4. Text commentary, statistics, analytics and highlights consume canonical simulation events. They do not independently decide what happened.
5. The 3D system is a constrained presentation/reconstruction layer. It may interpolate and animate movement, but it cannot change a recorded outcome.
6. Human manager commands and AI manager commands use the same validated command interface.

## Team control modes

Each team has an independent manager controller. Supported modes:

- Human vs AI.
- AI vs Human.
- Human vs Human.
- AI vs AI.

The controller mode can be changed during a match. A human can take over an AI team or hand a team back to AI. The match engine itself must not depend on who issued the command.

## In-match management

The match must accept validated commands during play, including substitutions, formation changes, mentality, team instructions, player roles and individual instructions. Commands are timestamped, ordered and applied at defined simulation boundaries or legal stoppages.

AI managers must make their own substitutions and tactical adjustments. AI decisions should be context-aware and use hysteresis to avoid oscillating between instructions.

## Match simulation

The target is credible football behaviour driven by player attributes, roles, tactical instructions, spatial relationships, player decisions, action execution, fatigue, match context and football rules.

The initial implementation should use explainable deterministic algorithms and seeded randomness. Machine learning is not a prerequisite.

## Highlights

The highlight pipeline runs after the authoritative match has completed:

1. Identify important events.
2. Group related events into coherent sequences.
3. Retrieve captured spatial traces and canonical event context.
4. Reconstruct player movement and ball travel.
5. Render short clips for goals, dangerous shots, important tackles, significant set pieces, meaningful offsides and selected exceptional passes/dribbles.

Do not render routine possession or every match event.

## Development principle

Build and calibrate the text simulator before building the 3D renderer. However, spatial state, event provenance and trace capture must be designed into the match engine from the beginning.
