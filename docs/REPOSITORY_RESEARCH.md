# Repository Research and Reuse Policy

## Existing project baseline

Repository: `zenith00014/Touchline-Genius-Match-Engine`

The previous `main` branch is retained as a historical reference. The `rebuild/clean-slate` branch is the new implementation line and intentionally starts without the previous source tree.

The old branch contained a small Rust workspace with:
- `match-core`: versioned match events, snapshots, replay envelopes and basic timeline validation.
- `commentary`: deterministic event-to-text rendering.
- `spatial`: event-to-presentation cues and normalized pitch coordinate helpers.
- An OpenFootManager integration design note.
- An Open Clutch XI renderer decision note.

These are useful design experiments, not a production match engine. They do not yet provide a complete player simulation, tactical engine, spatial football model, live manager control loop or production 3D viewer. Do not assume that the old implementation is complete or production-ready.

## OpenFootManager

Repository: https://github.com/openfootmanager/openfootmanager

Primary investigation target: its live match engine and manager command model.

Study:
- Live match lifecycle and clock.
- Match phases and stoppage time.
- Substitution validation and application.
- Tactical and player-role commands.
- Fatigue/condition updates.
- AI manager decision checkpoints.
- Event generation and match reports.
- Rules and instant simulation differences.

Preferred approach: build an adapter around the live engine if its current API, data model and licence permit it. Do not replace its live command lifecycle with an instant-result model. Before adopting code, inspect the exact current revision, licence, dependencies and tests. Any reused code must retain required notices and comply with its licence.

Important limitation to investigate: the existing zone-based spatial representation may not provide continuous coordinates for every player. If so, it cannot be treated as complete tracking data. Keep observed simulation state separate from presentation-only reconstructed positions.

## Open Clutch XI

Repository: https://github.com/chrisguindon/open-clutch-xi

Primary investigation target: presentation architecture and selected player/ball behaviour algorithms.

Study:
- Render-frame and simulation boundaries.
- Player movement and animation.
- Ball trajectory and interaction.
- Team role assignment and off-ball support.
- Goalkeeper presentation.
- Camera/replay pipeline.
- Deterministic fixed-step techniques.

Preferred approach: adapt only renderer-facing modules after a source-level dependency and licence audit. Do not run its match simulation alongside ours. Verify the licence and every bundled asset's individual terms before copying code or assets. Keep attribution and notices.

## OpenFootball

Repository: https://github.com/openfootball

Use as a possible source for fixtures, competitions and historical match records. It is not a player-tracking dataset or a complete player-attribute database. Verify the licence of each selected dataset/repository and record its provenance.

## CM0102 research

Potential references:
- https://github.com/maxevans60/cm0102-bosman-edition
- https://github.com/alondero/cm0102-decomp

Use primarily for behavioural study, historical comparison and test hypotheses. Reverse-engineering/decompilation repositories may have legal and licensing constraints. Do not copy recovered proprietary code or assets into this project without an explicit legal basis. Prefer independently implemented behaviours informed by observable results and lawful research.

## Football data and analytics

Potential resources:
- StatsBomb Open Data: https://github.com/statsbomb/open-data
- Metrica Sports Sample Data: https://github.com/metrica-sports/sample-data
- socceraction: https://github.com/ML-KULeuven/socceraction

Use these to study event distributions, selected tracking sequences, pitch control, expected threat and action valuation. Check dataset-specific terms, attribution requirements and coverage limitations. Never treat a small sample as representative of all football.

## Reuse decision process

For every candidate module or dataset, record:
1. Repository and exact commit/release.
2. File/module being considered.
3. Licence and asset-specific licence.
4. Dependencies and runtime assumptions.
5. Whether it contains authoritative football logic or presentation-only logic.
6. Adaptation effort and test coverage.
7. Attribution/notice obligations.
8. Final decision: reuse, adapt, study only or reject.

## Initial recommendation

Keep the new core independently designed. Evaluate OpenFootManager as the candidate live simulation foundation, Open Clutch XI as the candidate visual presentation reference, OpenFootball as a data source, and CM0102 as a behavioural benchmark. Do not merge whole repositories wholesale.
