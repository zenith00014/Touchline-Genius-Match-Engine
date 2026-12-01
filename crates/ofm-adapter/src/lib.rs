mod plan;
pub use plan::{OfmMatchPlan, PlanError, PresentationCursor, MatchInput, ScheduledCommand};

use match_core::{
    EventKind, MatchCommandRecord, MatchEvent as CanonicalEvent, MatchPhase as CanonicalPhase,
    MatchReplay, MatchSnapshot as CanonicalSnapshot, PitchLocation, ReplayHeader, Score,
    TeamSide, MATCH_SCHEMA_VERSION,
};
use ofm_engine::{
    EventType, LiveMatchState, MatchCommand, MatchConfig, MatchPhase, PlayerData, Side, TeamData,
    Zone,
};
use rand::SeedableRng;
use rand_chacha::ChaCha12Rng;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

pub const ENGINE_ID: &str = "openfootmanager-live-match";
pub const ENGINE_VERSION: &str = "e128a84b058700b358404526cac176d15778f222";

#[derive(Debug, Error)]
pub enum AdapterError {
    #[error("both teams must contain at least one player")]
    EmptyTeam,
    #[error("OFM rejected the match command: {0}")]
    CommandRejected(String),
    #[error("replay serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepOutput {
    pub snapshot: CanonicalSnapshot,
    pub events: Vec<CanonicalEvent>,
    pub finished: bool,
}

/// Runs OFM's live match state machine with a pinned ChaCha12 random stream.
/// This adapter does not introduce a second simulation or alter OFM outcomes.
pub struct OfmLiveMatch {
    match_id: Uuid,
    state: LiveMatchState,
    rng: ChaCha12Rng,
    replay: MatchReplay,
    next_event_sequence: u64,
}

impl OfmLiveMatch {
    pub fn new(
        match_id: Uuid,
        home: TeamData,
        away: TeamData,
        config: MatchConfig,
        home_bench: Vec<PlayerData>,
        away_bench: Vec<PlayerData>,
        allows_extra_time: bool,
        seed: u64,
    ) -> Result<Self, AdapterError> {
        if home.players.is_empty() || away.players.is_empty() {
            return Err(AdapterError::EmptyTeam);
        }

        let input = serde_json::json!({
            "home": home,
            "away": away,
            "config": config,
            "home_bench": home_bench,
            "away_bench": away_bench,
            "allows_extra_time": allows_extra_time,
        });
        let state = LiveMatchState::new(
            home,
            away,
            config,
            home_bench,
            away_bench,
            allows_extra_time,
        );
        let replay = MatchReplay {
            header: ReplayHeader {
                schema_version: MATCH_SCHEMA_VERSION,
                match_id,
                engine_id: ENGINE_ID.into(),
                engine_version: ENGINE_VERSION.into(),
                ruleset_version: "ofm-live-rules-v1".into(),
                rng_algorithm: "ChaCha12Rng/rand_chacha-0.10.0".into(),
                seed,
                input,
            },
            commands: Vec::new(),
            events: Vec::new(),
            snapshots: Vec::new(),
        };

        Ok(Self {
            match_id,
            state,
            rng: ChaCha12Rng::seed_from_u64(seed),
            replay,
            next_event_sequence: 0,
        })
    }

    /// Advance the official OFM live engine by one phase step/minute.
    pub fn step(&mut self) -> StepOutput {
        let result = self.state.step_minute(&mut self.rng);
        let events: Vec<_> = result
            .events
            .iter()
            .map(|event| {
                let sequence = self.next_event_sequence;
                self.next_event_sequence += 1;
                canonical_event(self.match_id, sequence, result.phase, event)
            })
            .collect();

        self.replay.events.extend(events.iter().cloned());
        let snapshot = CanonicalSnapshot {
            sequence: self.next_event_sequence,
            clock_seconds: u32::from(result.minute) * 60,
            phase: canonical_phase(result.phase),
            score: Score {
                home: u16::from(result.home_score),
                away: u16::from(result.away_score),
            },
            possession: Some(canonical_side(result.possession)),
            ball_location: Some(zone_location(result.ball_zone)),
        };
        self.replay.snapshots.push(snapshot.clone());

        StepOutput {
            snapshot,
            events,
            finished: result.is_finished || self.state.is_finished(),
        }
    }

    /// Commands are recorded in arrival order and applied only between engine steps.
    pub fn apply_command(&mut self, command: MatchCommand) -> Result<(), AdapterError> {
        let payload = serde_json::to_value(&command)?;
        self.state
            .apply_command(command)
            .map_err(AdapterError::CommandRejected)?;
        self.replay.commands.push(MatchCommandRecord {
            sequence: self.replay.commands.len() as u64,
            clock_seconds: u32::from(self.state.minute()) * 60,
            command_type: "ofm_match_command".into(),
            payload,
        });
        Ok(())
    }

    pub fn is_finished(&self) -> bool {
        self.state.is_finished()
    }

    pub fn phase(&self) -> CanonicalPhase {
        canonical_phase(self.state.phase())
    }

    pub fn minute(&self) -> u8 {
        self.state.minute()
    }

    pub fn replay(&self) -> &MatchReplay {
        &self.replay
    }

    pub fn into_replay(self) -> MatchReplay {
        self.replay
    }

    pub fn replay_json(&self) -> Result<String, AdapterError> {
        Ok(self.replay.to_json()?)
    }
}

fn canonical_event(
    match_id: Uuid,
    sequence: u64,
    phase: MatchPhase,
    event: &ofm_engine::MatchEvent,
) -> CanonicalEvent {
    CanonicalEvent {
        id: event_uuid(match_id, sequence, event),
        sequence,
        clock_seconds: u32::from(event.minute) * 60,
        phase: canonical_phase(phase),
        kind: canonical_event_kind(&event.event_type),
        side: Some(canonical_side(event.side)),
        primary_player_id: event.player_id.clone(),
        secondary_player_id: event.secondary_player_id.clone(),
        location: Some(zone_location(event.zone)),
        target: None,
        detail: serde_json::to_value(&event.detail).unwrap_or(serde_json::Value::Null),
    }
}

fn event_uuid(match_id: Uuid, sequence: u64, event: &ofm_engine::MatchEvent) -> Uuid {
    let mut name = sequence.to_be_bytes().to_vec();
    name.extend_from_slice(&serde_json::to_vec(event).expect("OFM match events are serializable"));
    Uuid::new_v5(&match_id, &name)
}

fn canonical_side(side: Side) -> TeamSide {
    match side {
        Side::Home => TeamSide::Home,
        Side::Away => TeamSide::Away,
    }
}

fn canonical_phase(phase: MatchPhase) -> CanonicalPhase {
    match phase {
        MatchPhase::PreKickOff => CanonicalPhase::PreMatch,
        MatchPhase::FirstHalf => CanonicalPhase::FirstHalf,
        MatchPhase::HalfTime => CanonicalPhase::HalfTime,
        MatchPhase::SecondHalf => CanonicalPhase::SecondHalf,
        MatchPhase::ExtraTimeFirstHalf => CanonicalPhase::ExtraTimeFirstHalf,
        MatchPhase::ExtraTimeHalfTime => CanonicalPhase::ExtraTimeHalfTime,
        MatchPhase::ExtraTimeSecondHalf => CanonicalPhase::ExtraTimeSecondHalf,
        MatchPhase::PenaltyShootout => CanonicalPhase::Penalties,
        MatchPhase::FullTime | MatchPhase::ExtraTimeEnd | MatchPhase::Finished => {
            CanonicalPhase::FullTime
        }
    }
}

fn canonical_event_kind(kind: &EventType) -> EventKind {
    match kind {
        EventType::KickOff => EventKind::KickOff,
        EventType::HalfTime => EventKind::HalfTime,
        EventType::SecondHalfStart => EventKind::SecondHalfStart,
        EventType::FullTime => EventKind::FullTime,
        EventType::PassCompleted => EventKind::PassCompleted,
        EventType::PassIntercepted => EventKind::PassIntercepted,
        EventType::Dribble => EventKind::Dribble,
        EventType::DribbleTackled => EventKind::DribbleTackled,
        EventType::Cross => EventKind::Cross,
        EventType::ShotOnTarget => EventKind::ShotOnTarget,
        EventType::ShotOffTarget => EventKind::ShotOffTarget,
        EventType::ShotBlocked => EventKind::ShotBlocked,
        EventType::ShotSaved => EventKind::ShotSaved,
        EventType::Goal => EventKind::Goal,
        EventType::PenaltyAwarded => EventKind::PenaltyAwarded,
        EventType::PenaltyGoal => EventKind::PenaltyGoal,
        EventType::PenaltyMiss => EventKind::PenaltyMiss,
        EventType::ShootoutGoal => EventKind::ShootoutGoal,
        EventType::ShootoutMiss => EventKind::ShootoutMiss,
        EventType::Tackle => EventKind::Tackle,
        EventType::Interception => EventKind::Interception,
        EventType::Clearance => EventKind::Clearance,
        EventType::Foul => EventKind::Foul,
        EventType::YellowCard => EventKind::YellowCard,
        EventType::RedCard => EventKind::RedCard,
        EventType::SecondYellow => EventKind::SecondYellow,
        EventType::Corner => EventKind::Corner,
        EventType::FreeKick => EventKind::FreeKick,
        EventType::Injury => EventKind::Injury,
        EventType::GoalKick => EventKind::GoalKick,
        EventType::Substitution => EventKind::Substitution,
    }
}

fn zone_location(zone: Zone) -> PitchLocation {
    let x = match zone {
        Zone::HomeBox => 0.05,
        Zone::HomeDefense => 0.25,
        Zone::Midfield => 0.50,
        Zone::AwayDefense => 0.75,
        Zone::AwayBox => 0.95,
    };
    PitchLocation { x, y: 0.5 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_mapping_covers_extra_time_and_shootout() {
        assert_eq!(
            canonical_phase(MatchPhase::ExtraTimeSecondHalf),
            CanonicalPhase::ExtraTimeSecondHalf
        );
        assert_eq!(
            canonical_phase(MatchPhase::PenaltyShootout),
            CanonicalPhase::Penalties
        );
        assert_eq!(
            canonical_phase(MatchPhase::Finished),
            CanonicalPhase::FullTime
        );
    }

    #[test]
    fn event_ids_are_stable_and_change_when_the_event_changes() {
        let id = Uuid::from_u128(7);
        let mut event = ofm_engine::MatchEvent::new(12, EventType::PassCompleted, Side::Home, Zone::Midfield);
        assert_eq!(event_uuid(id, 3, &event), event_uuid(id, 3, &event));
        assert_ne!(event_uuid(id, 3, &event), event_uuid(id, 4, &event));
        event.event_type = EventType::Goal;
        assert_ne!(event_uuid(id, 3, &event), event_uuid(id, 3, &ofm_engine::MatchEvent::new(12, EventType::PassCompleted, Side::Home, Zone::Midfield)));
    }

    #[test]
    fn zones_map_to_normalized_pitch_coordinates() {
        assert_eq!(zone_location(Zone::Midfield), PitchLocation { x: 0.5, y: 0.5 });
        assert_eq!(zone_location(Zone::AwayBox), PitchLocation { x: 0.95, y: 0.5 });
    }
}
