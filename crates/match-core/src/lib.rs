use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

pub const MATCH_SCHEMA_VERSION: u16 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchPhase {
    PreMatch,
    FirstHalf,
    HalfTime,
    SecondHalf,
    ExtraTimeFirstHalf,
    ExtraTimeHalfTime,
    ExtraTimeSecondHalf,
    Penalties,
    FullTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeamSide {
    Home,
    Away,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    KickOff,
    PassCompleted,
    PassIntercepted,
    Dribble,
    DribbleTackled,
    Cross,
    ShotOnTarget,
    ShotOffTarget,
    ShotBlocked,
    ShotSaved,
    Goal,
    PenaltyAwarded,
    PenaltyGoal,
    PenaltyMiss,
    Tackle,
    Interception,
    Clearance,
    Foul,
    YellowCard,
    RedCard,
    SecondYellow,
    Corner,
    FreeKick,
    Injury,
    GoalKick,
    Substitution,
    HalfTime,
    SecondHalfStart,
    FullTime,
    ShootoutGoal,
    ShootoutMiss,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PitchLocation {
    /// Normalized pitch coordinate in [0, 1], home attacks toward increasing x.
    pub x: f32,
    /// Normalized pitch coordinate in [0, 1].
    pub y: f32,
}

impl PitchLocation {
    pub fn validate(&self) -> bool {
        self.x.is_finite() && self.y.is_finite()
            && (0.0..=1.0).contains(&self.x)
            && (0.0..=1.0).contains(&self.y)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchEvent {
    pub id: Uuid,
    pub sequence: u64,
    /// Match clock in seconds, including stoppage time.
    pub clock_seconds: u32,
    pub phase: MatchPhase,
    pub kind: EventKind,
    pub side: Option<TeamSide>,
    pub primary_player_id: Option<String>,
    pub secondary_player_id: Option<String>,
    pub location: Option<PitchLocation>,
    pub target: Option<PitchLocation>,
    /// Event-specific simulator data. Keep structured fields stable and versioned.
    pub detail: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Score {
    pub home: u16,
    pub away: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchSnapshot {
    pub sequence: u64,
    pub clock_seconds: u32,
    pub phase: MatchPhase,
    pub score: Score,
    pub possession: Option<TeamSide>,
    pub ball_location: Option<PitchLocation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchCommandRecord {
    pub sequence: u64,
    pub clock_seconds: u32,
    pub command_type: String,
    pub payload: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayHeader {
    pub schema_version: u16,
    pub match_id: Uuid,
    pub engine_id: String,
    pub engine_version: String,
    pub ruleset_version: String,
    pub rng_algorithm: String,
    pub seed: u64,
    pub input: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchReplay {
    pub header: ReplayHeader,
    pub commands: Vec<MatchCommandRecord>,
    pub events: Vec<MatchEvent>,
    pub snapshots: Vec<MatchSnapshot>,
}

impl MatchReplay {
    pub fn validate(&self) -> Result<(), TimelineError> {
        if self.header.schema_version != MATCH_SCHEMA_VERSION {
            return Err(TimelineError::UnsupportedSchema(self.header.schema_version));
        }

        let mut previous_sequence = None;
        let mut previous_clock = 0;
        for event in &self.events {
            if let Some(previous) = previous_sequence {
                if event.sequence <= previous {
                    return Err(TimelineError::NonIncreasingSequence);
                }
            }
            if event.clock_seconds < previous_clock {
                return Err(TimelineError::ClockMovedBackwards);
            }
            if event.location.as_ref().is_some_and(|p| !p.validate())
                || event.target.as_ref().is_some_and(|p| !p.validate())
            {
                return Err(TimelineError::InvalidLocation);
            }
            previous_sequence = Some(event.sequence);
            previous_clock = event.clock_seconds;
        }
        Ok(())
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TimelineError {
    #[error("unsupported match schema version: {0}")]
    UnsupportedSchema(u16),
    #[error("event sequence numbers must be strictly increasing")]
    NonIncreasingSequence,
    #[error("match clock moved backwards")]
    ClockMovedBackwards,
    #[error("pitch coordinates must be finite and normalized to [0, 1]")]
    InvalidLocation,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn replay(events: Vec<MatchEvent>) -> MatchReplay {
        MatchReplay {
            header: ReplayHeader {
                schema_version: MATCH_SCHEMA_VERSION,
                match_id: Uuid::nil(),
                engine_id: "test".into(),
                engine_version: "0.1.0".into(),
                ruleset_version: "test".into(),
                rng_algorithm: "test".into(),
                seed: 42,
                input: serde_json::json!({}),
            },
            commands: vec![],
            events,
            snapshots: vec![],
        }
    }

    fn event(sequence: u64, clock_seconds: u32) -> MatchEvent {
        MatchEvent {
            id: Uuid::nil(),
            sequence,
            clock_seconds,
            phase: MatchPhase::FirstHalf,
            kind: EventKind::PassCompleted,
            side: Some(TeamSide::Home),
            primary_player_id: None,
            secondary_player_id: None,
            location: Some(PitchLocation { x: 0.2, y: 0.5 }),
            target: None,
            detail: serde_json::json!({}),
        }
    }

    #[test]
    fn accepts_ordered_timeline() {
        assert!(replay(vec![event(0, 0), event(1, 20)]).validate().is_ok());
    }

    #[test]
    fn rejects_duplicate_sequence() {
        assert_eq!(
            replay(vec![event(1, 0), event(1, 10)]).validate(),
            Err(TimelineError::NonIncreasingSequence)
        );
    }

    #[test]
    fn rejects_clock_regression() {
        assert_eq!(
            replay(vec![event(0, 30), event(1, 20)]).validate(),
            Err(TimelineError::ClockMovedBackwards)
        );
    }

    #[test]
    fn rejects_out_of_bounds_pitch_location() {
        let mut invalid = event(0, 0);
        invalid.location = Some(PitchLocation { x: 1.2, y: 0.5 });
        assert_eq!(
            replay(vec![invalid]).validate(),
            Err(TimelineError::InvalidLocation)
        );
    }

    #[test]
    fn replay_round_trips_json() {
        let original = replay(vec![event(0, 0)]);
        let json = original.to_json().unwrap();
        assert_eq!(MatchReplay::from_json(&json).unwrap(), original);
    }
}
