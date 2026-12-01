use crate::{
    canonical_event, canonical_phase, canonical_side, zone_location, AdapterError, ENGINE_ID,
    ENGINE_VERSION,
};
use match_core::{
    MatchCommandRecord, MatchEvent, MatchReplay, MatchSnapshot, ReplayHeader, Score,
    MATCH_SCHEMA_VERSION,
};
use ofm_engine::{LiveMatchState, MatchCommand, MatchConfig, PlayerData, TeamData};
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
    #[error("serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("idempotency key is empty")]
    EmptyIdempotencyKey,
    #[error("idempotency key was reused with a different command or effective time")]
    IdempotencyConflict,
    #[error("scheduled command sequence numbers must be unique")]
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
    pub fn simulate(match_id: Uuid, input: MatchInput, seed: u64) -> Result<Self, PlanError> {
        Self::simulate_revision(match_id, input, seed, Vec::new(), 1)
    }

    pub fn simulate_revision(
        match_id: Uuid,
        input: MatchInput,
        seed: u64,
        mut commands: Vec<ScheduledCommand>,
        revision: u64,
    ) -> Result<Self, PlanError> {
        if input.home.players.is_empty() || input.away.players.is_empty() {
            return Err(AdapterError::EmptyTeam.into());
        }
        commands.sort_by_key(|command| (command.effective_minute, command.sequence));
        validate_commands(&commands)?;

        let mut state = LiveMatchState::new(
            input.home.clone(),
            input.away.clone(),
            input.config.clone(),
            input.home_bench.clone(),
            input.away_bench.clone(),
            input.allows_extra_time,
        );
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
                let payload = serde_json::json!({
                    "effective_minute": scheduled.effective_minute,
                    "idempotency_key": scheduled.idempotency_key,
                    "command": scheduled.command,
                });
                state
                    .apply_command(scheduled.command.clone())
                    .map_err(AdapterError::CommandRejected)?;
                command_records.push(MatchCommandRecord {
                    sequence: scheduled.sequence,
                    clock_seconds: u32::from(scheduled.effective_minute) * 60,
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
                        rng_algorithm: "ChaCha12Rng/rand_chacha-0.10.0".into(),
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
        if let Some(existing) = self
            .commands
            .iter()
            .find(|item| item.idempotency_key == idempotency_key)
        {
            let existing_command = serde_json::to_value(&existing.command)?;
            let requested_command = serde_json::to_value(&command)?;
            if existing.effective_minute == effective_minute
                && existing_command == requested_command
            {
                return Ok(self.clone());
            }
            return Err(PlanError::IdempotencyConflict);
        }

        let sequence = match self.commands.iter().map(|item| item.sequence).max() {
            Some(last) => last.checked_add(1).ok_or(PlanError::InvalidCommandOrder)?,
            None => 0,
        };
        let next_revision = self
            .revision
            .checked_add(1)
            .ok_or(PlanError::InvalidCommandOrder)?;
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
            next_revision,
        )?;

        if locked_event_count > rebuilt.events.len()
            || self.events[..locked_event_count] != rebuilt.events[..locked_event_count]
        {
            return Err(PlanError::PlayedPrefixChanged);
        }
        if locked_event_count > 0 {
            let locked_clock = self.events[locked_event_count - 1].clock_seconds;
            let old_snapshots: Vec<_> = self
                .snapshots
                .iter()
                .filter(|snapshot| snapshot.clock_seconds <= locked_clock)
                .collect();
            let new_snapshots: Vec<_> = rebuilt
                .snapshots
                .iter()
                .filter(|snapshot| snapshot.clock_seconds <= locked_clock)
                .collect();
            if old_snapshots != new_snapshots {
                return Err(PlanError::PlayedPrefixChanged);
            }
        }
        Ok(rebuilt)
    }

    /// Build the portable replay envelope, including command timing and idempotency keys.
    pub fn to_replay(&self) -> Result<MatchReplay, PlanError> {
        let commands = self.commands.iter().map(|item| {
            let payload = serde_json::json!({
                "effective_minute": item.effective_minute,
                "idempotency_key": item.idempotency_key,
                "command": item.command,
            });
            MatchCommandRecord {
                sequence: item.sequence,
                clock_seconds: u32::from(item.effective_minute) * 60,
                command_type: "ofm_match_command".into(),
                payload,
            }
        }).collect();
        Ok(MatchReplay {
            header: ReplayHeader {
                schema_version: MATCH_SCHEMA_VERSION,
                match_id: self.match_id,
                engine_id: ENGINE_ID.into(),
                engine_version: ENGINE_VERSION.into(),
                ruleset_version: "ofm-live-rules-v1".into(),
                rng_algorithm: "ChaCha12Rng/rand_chacha-0.10.0".into(),
                seed: self.seed,
                input: serde_json::to_value(&self.input)?,
            },
            commands,
            events: self.events.clone(),
            snapshots: self.snapshots.clone(),
        })
    }

    /// Release newly due events only. Future plan events remain private.
    pub fn release_due(
        &self,
        cursor: &mut PresentationCursor,
        clock_seconds: u32,
    ) -> Result<Vec<MatchEvent>, PlanError> {
        advance_cursor_clock(cursor, clock_seconds)?;
        let due: Vec<_> = self
            .events
            .iter()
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

fn advance_cursor_clock(
    cursor: &mut PresentationCursor,
    clock_seconds: u32,
) -> Result<(), PlanError> {
    if clock_seconds < cursor.clock_seconds {
        return Err(PlanError::PresentationClockRegression);
    }
    cursor.clock_seconds = clock_seconds;
    Ok(())
}

fn validate_commands(commands: &[ScheduledCommand]) -> Result<(), PlanError> {
    let mut keys = std::collections::HashSet::new();
    let mut previous_sequence = None;
    for command in commands {
        if command.idempotency_key.trim().is_empty() {
            return Err(PlanError::EmptyIdempotencyKey);
        }
        if !keys.insert(command.idempotency_key.as_str()) {
            return Err(PlanError::IdempotencyConflict);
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
    use ofm_engine::{PlayStyle, Position, Side};

    fn team(prefix: &str) -> TeamData {
        let positions = [
            Position::Goalkeeper,
            Position::Defender,
            Position::Defender,
            Position::Defender,
            Position::Defender,
            Position::Midfielder,
            Position::Midfielder,
            Position::Midfielder,
            Position::Midfielder,
            Position::Forward, Position::Forward,
        ];
        let players = positions
            .into_iter()
            .enumerate()
            .map(|(index, position)| {
            serde_json::from_value(serde_json::json!({
                "id": format!("{prefix}-{index}"),
                "name": format!("Player {index}"),
                "position": position,
                "condition": 85,
                "pace": 65,
                "stamina": 65,
                "strength": 65,
                "passing": 65,
                "shooting": 65,
                "tackling": 65,
                "dribbling": 65,
                "defending": 65,
                "positioning": 65,
                "vision": 65,
                "decisions": 65
            }))
            .unwrap()
            })
            .collect();
        TeamData {
            id: prefix.into(),
            name: prefix.into(),
            formation: "4-4-2".into(),
            play_style: PlayStyle::Balanced,
            players,
            tactics: Default::default(),
        }
    }

    fn input() -> MatchInput {
        MatchInput {
            home: team("home"),
            away: team("away"),
            config: MatchConfig::default(),
            home_bench: vec![],
            away_bench: vec![],
            allows_extra_time: false,
        }
    }

    #[test]
    fn same_seed_and_input_produce_identical_full_match_plans() {
        let id = Uuid::from_u128(42);
        let first = OfmMatchPlan::simulate(id, input(), 1234).unwrap();
        let second = OfmMatchPlan::simulate(id, input(), 1234).unwrap();
        assert!(first.finished);
        assert_eq!(first.events, second.events);
        assert_eq!(first.snapshots, second.snapshots);
    }

    #[test]
    fn tactical_recalculation_preserves_locked_event_prefix() {
        let plan = OfmMatchPlan::simulate(Uuid::from_u128(43), input(), 99).unwrap();
        let locked = plan
            .events
            .iter()
            .take_while(|event| event.clock_seconds < 20 * 60)
            .count();
        assert!(locked > 0);
        let rebuilt = plan.recalculate(
            MatchCommand::ChangePlayStyle {
                side: Side::Home,
                play_style: PlayStyle::Attacking,
            },
            20,
            "tactic-change-1",
            locked,
        ).unwrap();
        assert_eq!(rebuilt.revision, plan.revision + 1);
        assert_eq!(&rebuilt.events[..locked], &plan.events[..locked]);
    }

    #[test]
    fn retrying_the_same_command_is_idempotent() {
        let plan = OfmMatchPlan::simulate(Uuid::from_u128(46), input(), 10).unwrap();
        let command = MatchCommand::ChangePlayStyle {
            side: Side::Home,
            play_style: PlayStyle::Attacking,
        };
        let first = plan
            .recalculate(command.clone(), 20, "retry-key", 0)
            .unwrap();
        let retry = first
            .recalculate(command, 20, "retry-key", 0)
            .unwrap();
        assert_eq!(retry.revision, first.revision);
        assert_eq!(retry.events, first.events);
    }

    #[test]
    fn reusing_a_command_key_for_different_input_is_rejected() {
        let plan = OfmMatchPlan::simulate(Uuid::from_u128(47), input(), 11).unwrap();
        let first = plan
            .recalculate(
                MatchCommand::ChangePlayStyle {
                    side: Side::Home,
                    play_style: PlayStyle::Attacking,
                },
                20,
                "conflict-key",
                0,
            )
            .unwrap();
        let result = first.recalculate(
            MatchCommand::ChangePlayStyle {
                side: Side::Home,
                play_style: PlayStyle::Defensive,
            },
            20,
            "conflict-key",
            0,
        );
        assert!(matches!(result, Err(PlanError::IdempotencyConflict)));
    }

    #[test]
    fn presentation_releases_only_events_due_at_the_cursor_clock() {
        let plan = OfmMatchPlan::simulate(Uuid::from_u128(44), input(), 7).unwrap();
        let mut cursor = PresentationCursor::default();
        let released = plan.release_due(&mut cursor, 0).unwrap();
        assert!(!released.is_empty());
        assert!(released.iter().all(|event| event.clock_seconds == 0));
        assert!(plan.release_due(&mut cursor, 0).unwrap().is_empty());
    }

    #[test]
    fn replay_envelope_contains_engine_identity_and_seed() {
        let plan = OfmMatchPlan::simulate(Uuid::from_u128(45), input(), 8).unwrap();
        let replay = plan.to_replay().unwrap();
        assert_eq!(replay.header.engine_id, ENGINE_ID);
        assert_eq!(replay.header.seed, 8);
        assert_eq!(replay.header.rng_algorithm, "ChaCha12Rng/rand_chacha-0.10.0");
        assert!(replay.validate().is_ok());
    }

    #[test]
    fn replay_preserves_command_effective_time_and_idempotency_key() {
        let command = MatchCommand::ChangePlayStyle {
            side: Side::Home,
            play_style: PlayStyle::Attacking,
        };
        let scheduled = ScheduledCommand {
            sequence: 0,
            effective_minute: 20,
            idempotency_key: "tactic-20".into(),
            command,
        };
        let plan = OfmMatchPlan::simulate_revision(
            Uuid::from_u128(48),
            input(),
            12,
            vec![scheduled],
            2,
        )
        .unwrap();
        let replay = plan.to_replay().unwrap();
        assert_eq!(replay.commands.len(), 1);
        assert_eq!(replay.commands[0].clock_seconds, 20 * 60);
        assert_eq!(replay.commands[0].payload["effective_minute"], 20);
        assert_eq!(replay.commands[0].payload["idempotency_key"], "tactic-20");
        assert_eq!(replay.commands[0].payload["command"]["ChangePlayStyle"]["play_style"], "Attacking");
    }

    #[test]
    fn command_validation_rejects_duplicate_idempotency_keys() {
        let command = MatchCommand::ChangePlayStyle {
            side: Side::Home,
            play_style: PlayStyle::Attacking,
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
            Err(PlanError::IdempotencyConflict)
        ));
    }

    #[test]
    fn commands_cannot_be_reordered_to_apply_before_an_earlier_accepted_command() {
        let command = MatchCommand::ChangePlayStyle {
            side: Side::Home,
            play_style: PlayStyle::Attacking,
        };
        let commands = vec![
            ScheduledCommand {
                sequence: 1,
                effective_minute: 10,
                idempotency_key: "later-arrival".into(),
                command: command.clone(),
            },
            ScheduledCommand {
                sequence: 0,
                effective_minute: 20,
                idempotency_key: "earlier-arrival".into(),
                command,
            },
        ];
        assert!(matches!(
            validate_commands(&commands),
            Err(PlanError::InvalidCommandOrder)
        ));
    }

    #[test]
    fn presentation_cursor_rejects_clock_regression() {
        let mut cursor = PresentationCursor {
            next_event_sequence: 0,
            clock_seconds: 1200,
        };
        assert!(matches!(
            advance_cursor_clock(&mut cursor, 1199),
            Err(PlanError::PresentationClockRegression)
        ));
        assert_eq!(cursor.clock_seconds, 1200);
    }
}
