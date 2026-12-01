use crate::{
    canonical_event, canonical_phase, canonical_side, zone_location, AdapterError, ENGINE_ID,
    ENGINE_VERSION,
};
use match_core::{
    MatchCommandRecord, MatchEvent, MatchReplay, MatchSnapshot, ReplayHeader, Score,
    MATCH_SCHEMA_VERSION,
};
use ofm_engine::{LiveMatchState, MatchCommand, MatchConfig, MatchPhase, PlayerData, TeamData};
use rand::SeedableRng;
use rand_chacha::ChaCha12Rng;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Complete immutable input needed to reproduce a match from kickoff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchInput {
    pub home: TeamData,
    pub away: TeamData,
    pub config: MatchConfig,
    pub home_bench: Vec<PlayerData>,
    pub away_bench: Vec<PlayerData>,
    pub allows_extra_time: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledCommand {
    pub sequence: u64,
    /// Applied immediately before the first engine step whose current minute
    /// is at least this value. Half-time commands use the half-time boundary.
    pub effective_minute: u8,
    pub idempotency_key: String,
    pub command: MatchCommand,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfmMatchPlan {
    pub match_id: Uuid,
    pub revision: u64,
    pub seed: u64,
    pub input: MatchInput,
    pub commands: Vec<ScheduledCommand>,
    pub events: Vec<MatchEvent>,
    pub snapshots: Vec<MatchSnapshot>,
    pub finished: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresentationCursor {
    /// Sequence number of the next event not yet released to clients.
    pub next_event_sequence: u64,
    pub clock_seconds: u32,
}

#[derive(Debug, Error)]
pub enum PlanError {
    #[error(transparent)]
    Adapter(#[from] AdapterError),
    #[error("serialization failed: {0}")]\n    Serialization(#[from] serde_json::Error),\n    #[error("idempotency key is empty")]
    EmptyIdempotencyKey,
    #[error("idempotency key has already been used")]
    DuplicateIdempotencyKey,
    #[error("scheduled command sequence numbers must be unique and increasing")]
    InvalidCommandOrder,
    #[error("a command was scheduled after the match had finished")]
    CommandAfterFullTime,
    #[error("match simulation exceeded its safety step limit")]
    StepLimitExceeded,
    #[error("locked event prefix differs after recalculation")]
    PlayedPrefixChanged,
    #[error("locked event count exceeds the current timeline")]
    InvalidLockedPrefix,
    #[error("presentation clock cannot move backwards")]
    PresentationClockRegression,
}

impl OfmMatchPlan {
    pub fn simulate(
        match_id: Uuid,
        input: MatchInput,
        seed: u64,
    ) -> Result<Self, PlanError> {
        Self::simulate_revision(match_id, input, seed, Vec::new(), 1)
    }

    pub fn simulate_revision(
        match_id: Uuid,
        input: MatchInput,
        seed: u64,
        mut commands: Vec<ScheduledCommand>,
        revision: u64,
    ) -> Result<Self, PlanError> {
        commands.sort_by_key(|command| (command.effective_minute, command.sequence));
        validate_commands(&commands)?;

        let state = LiveMatchState::new(
            input.home.clone(),
            input.away.clone(),
            input.config.clone(),
            input.home_bench.clone(),
            input.away_bench.clone(),
            input.allows_extra_time,
        );
        let mut state = state;
        let mut rng = ChaCha12Rng::seed_from_u64(seed);
        let mut command_index = 0usize;
        let mut next_sequence = 0u64;
        let mut events = Vec::new();
        let mut snapshots = Vec::new();
        let mut command_records = Vec::with_capacity(commands.len());

        for _ in 0..256 {
            while command_index < commands.len()
                && commands[command_index].effective_minute <= state.minute()
            {
                if state.is_finished() {
                    return Err(PlanError::CommandAfterFullTime);
                }
                let scheduled = &commands[command_index];
                let payload = serde_json::to_value(&scheduled.command)?;
                state
                    .apply_command(scheduled.command.clone())
                    .map_err(AdapterError::CommandRejected)?;
                command_records.push(MatchCommandRecord {
                    sequence: scheduled.sequence,
                    clock_seconds: u32::from(state.minute()) * 60,
                    command_type: "ofm_match_command".into(),
                    payload,
                });
                command_index += 1;
            }

            let result = state.step_minute(&mut rng);
            for event in &result.events {
                events.push(canonical_event(
                    match_id,
                    next_sequence,
                    result.phase,
                    event,
                ));
                next_sequence += 1;
            }

            snapshots.push(MatchSnapshot {
                sequence: next_sequence,
                clock_seconds: u32::from(result.minute) * 60,
                phase: canonical_phase(result.phase),
                score: Score {
                    home: u16::from(result.home_score),
                    away: u16::from(result.away_score),
                },
                possession: Some(canonical_side(result.possession)),
                ball_location: Some(zone_location(result.ball_zone)),
            });

            if result.is_finished || state.is_finished() {
                if command_index != commands.len() {
                    return Err(PlanError::CommandAfterFullTime);
                }
                let replay = MatchReplay {
                    header: ReplayHeader {
                        schema_version: MATCH_SCHEMA_VERSION,
                        match_id,
                        engine_id: ENGINE_ID.into(),
                        engine_version: ENGINE_VERSION.into(),
                        ruleset_version: "ofm-live-rules-v1".into(),
                        rng_algorithm: "ChaCha12Rng".into(),
                        seed,
                        input: serde_json::to_value(&input)?,
                    },
                    commands: command_records,
                    events: events.clone(),
                    snapshots: snapshots.clone(),
                };
                replay.validate().map_err(|error| {
                    AdapterError::CommandRejected(format!("invalid generated timeline: {error}"))
                })?;
                return Ok(Self {
                    match_id,
                    revision,
                    seed,
                    input,
                    commands,
                    events,
                    snapshots,
                    finished: true,
                });
            }
        }

        Err(PlanError::StepLimitExceeded)
    }

    /// Rebuild from kickoff, then retain the already-released event prefix only
    /// if the deterministic rerun reproduces it byte-for-byte at the model level.
    pub fn recalculate(
        &self,
        command: MatchCommand,
        effective_minute: u8,
        idempotency_key: impl Into<String>,
        locked_event_count: usize,
    ) -> Result<Self, PlanError> {
        if locked_event_count > self.events.len() {
            return Err(PlanError::InvalidLockedPrefix);
        }
        let idempotency_key = idempotency_key.into();
        if idempotency_key.trim().is_empty() {
            return Err(PlanError::EmptyIdempotencyKey);
        }
        if self.commands.iter().any(|item| item.idempotency_key == idempotency_key) {
            return Err(PlanError::DuplicateIdempotencyKey);
        }

        let sequence = self.commands.iter().map(|item| item.sequence).max()
            .map_or(0, |last| last + 1);
        let mut commands = self.commands.clone();
        commands.push(ScheduledCommand {
            sequence,
            effective_minute,
            idempotency_key,
            command,
        });

        let rebuilt = Self::simulate_revision(
            self.match_id,
            self.input.clone(),
            self.seed,
            commands,
            self.revision + 1,
        )?;

        if self.events[..locked_event_count] != rebuilt.events[..locked_event_count] {
            return Err(PlanError::PlayedPrefixChanged);
        }
        Ok(rebuilt)
    }

    /// Release newly due events only. Future plan events remain private.
    pub fn release_due(
        &self,
        cursor: &mut PresentationCursor,
        clock_seconds: u32,
    ) -> Result<Vec<MatchEvent>, PlanError> {
        advance_cursor_clock(cursor, clock_seconds)?;
        let due: Vec<_> = self.events.iter()
            .filter(|event| {
                event.sequence >= cursor.next_event_sequence
                    && event.clock_seconds <= clock_seconds
            })
            .cloned()
            .collect();
        if let Some(last) = due.last() {
            cursor.next_event_sequence = last.sequence + 1;
        }
        Ok(due)
    }
}

fn advance_cursor_clock(cursor: &mut PresentationCursor, clock_seconds: u32) -> Result<(), PlanError> {\n    if clock_seconds < cursor.clock_seconds { return Err(PlanError::PresentationClockRegression); }\n    cursor.clock_seconds = clock_seconds;\n    Ok(())\n}\n\nfn validate_commands(commands: &[ScheduledCommand]) -> Result<(), PlanError> {
    let mut keys = std::collections::HashSet::new();
    let mut previous_sequence = None;
    for command in commands {
        if command.idempotency_key.trim().is_empty() {
            return Err(PlanError::EmptyIdempotencyKey);
        }
        if !keys.insert(command.idempotency_key.as_str()) {
            return Err(PlanError::DuplicateIdempotencyKey);
        }
        if previous_sequence.is_some_and(|previous| command.sequence <= previous) {
            return Err(PlanError::InvalidCommandOrder);
        }
        previous_sequence = Some(command.sequence);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_validation_rejects_duplicate_idempotency_keys() {
        let command = MatchCommand::ChangePlayStyle {
            side: ofm_engine::Side::Home,
            play_style: ofm_engine::PlayStyle::Attacking,
        };
        let items = vec![
            ScheduledCommand {
                sequence: 0,
                effective_minute: 10,
                idempotency_key: "same".into(),
                command: command.clone(),
            },
            ScheduledCommand {
                sequence: 1,
                effective_minute: 20,
                idempotency_key: "same".into(),
                command,
            },
        ];
        assert!(matches!(
            validate_commands(&items),
            Err(PlanError::DuplicateIdempotencyKey)
        ));
    }

    #[test]
    fn presentation_cursor_rejects_clock_regression() {
        let mut cursor = PresentationCursor {
            next_event_sequence: 0,
            clock_seconds: 1200,
        };
        assert!(matches!(
            cursor.clock_seconds.checked_sub(1).map(|clock| {
                let dummy = OfmMatchPlan {
                    match_id: Uuid::nil(),
                    revision: 1,
                    seed: 1,
                    input: MatchInput {
                        home: panic_team(),
                        away: panic_team(),
                        config: MatchConfig::default(),
                        home_bench: vec![],
                        away_bench: vec![],
                        allows_extra_time: false,
                    },
                    commands: vec![],
                    events: vec![],
                    snapshots: vec![],
                    finished: true,
                };
                dummy.release_due(&mut cursor, clock)
            }),
            Some(Err(PlanError::PresentationClockRegression))
        ));
    }

    fn panic_team() -> TeamData {
        // The cursor test does not execute simulation; construct the smallest
        // valid OFM team using the public data type's default implementation.
        TeamData::default()
    }
}
