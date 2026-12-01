use match_core::{EventKind, MatchEvent, PitchLocation, TeamSide};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActorPose {
    pub player_id: String,
    pub position: PitchLocation,
    pub role: PoseRole,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PoseRole {
    BallCarrier,
    Receiver,
    Defender,
    Goalkeeper,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpatialFrame {
    pub event_sequence: u64,
    pub clock_seconds: u32,
    pub ball: Option<PitchLocation>,
    pub actors: Vec<ActorPose>,
    pub presentation: PresentationAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresentationAction {
    Idle,
    Pass,
    Dribble,
    Cross,
    Shot,
    Save,
    Goal,
    Tackle,
    Foul,
    SetPiece,
    Substitution,
    Whistle,
}

/// Maps an already-decided football event to a lightweight presentation cue.
/// It does not create players, decide outcomes, or update the score.
pub fn frame_from_event(event: &MatchEvent) -> SpatialFrame {
    let presentation = match event.kind {
        EventKind::PassCompleted | EventKind::PassIntercepted => PresentationAction::Pass,
        EventKind::Dribble | EventKind::DribbleTackled => PresentationAction::Dribble,
        EventKind::Cross => PresentationAction::Cross,
        EventKind::ShotOnTarget | EventKind::ShotOffTarget | EventKind::ShotBlocked => {
            PresentationAction::Shot
        }
        EventKind::ShotSaved => PresentationAction::Save,
        EventKind::Goal | EventKind::PenaltyGoal | EventKind::ShootoutGoal => {
            PresentationAction::Goal
        }
        EventKind::Tackle | EventKind::Interception => PresentationAction::Tackle,
        EventKind::Foul | EventKind::YellowCard | EventKind::RedCard | EventKind::SecondYellow => {
            PresentationAction::Foul
        }
        EventKind::Corner | EventKind::FreeKick | EventKind::PenaltyAwarded => {
            PresentationAction::SetPiece
        }
        EventKind::Substitution => PresentationAction::Substitution,
        EventKind::HalfTime | EventKind::SecondHalfStart | EventKind::FullTime => {
            PresentationAction::Whistle
        }
        _ => PresentationAction::Idle,
    };

    let mut actors = Vec::new();
    if let (Some(player_id), Some(position)) =
        (event.primary_player_id.as_ref(), event.location.as_ref())
    {
        actors.push(ActorPose {
            player_id: player_id.clone(),
            position: position.clone(),
            role: PoseRole::BallCarrier,
        });
    }
    if let (Some(player_id), Some(position)) =
        (event.secondary_player_id.as_ref(), event.target.as_ref())
    {
        actors.push(ActorPose {
            player_id: player_id.clone(),
            position: position.clone(),
            role: PoseRole::Receiver,
        });
    }

    SpatialFrame {
        event_sequence: event.sequence,
        clock_seconds: event.clock_seconds,
        ball: event.target.clone().or_else(|| event.location.clone()),
        actors,
        presentation,
    }
}

/// Converts normalized match coordinates to a renderer-friendly pitch plane.
/// Away-side coordinates are mirrored so the renderer can keep a consistent attack direction.
pub fn to_pitch_plane(location: &PitchLocation, side: Option<TeamSide>) -> (f32, f32) {
    let x = match side {
        Some(TeamSide::Away) => 1.0 - location.x,
        _ => location.x,
    };
    (x, location.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use match_core::{MatchPhase};

    #[test]
    fn goal_event_becomes_goal_presentation_not_a_new_goal_decision() {
        let event = MatchEvent {
            id: uuid::Uuid::nil(),
            sequence: 8,
            clock_seconds: 2700,
            phase: MatchPhase::SecondHalf,
            kind: EventKind::Goal,
            side: Some(TeamSide::Home),
            primary_player_id: Some("striker-1".into()),
            secondary_player_id: None,
            location: Some(PitchLocation { x: 0.9, y: 0.5 }),
            target: None,
            detail: serde_json::json!({}),
        };
        let frame = frame_from_event(&event);
        assert_eq!(frame.presentation, PresentationAction::Goal);
        assert_eq!(frame.event_sequence, 8);
        assert_eq!(frame.actors[0].player_id, "striker-1");
    }

    #[test]
    fn away_pitch_coordinates_are_mirrored() {
        let point = PitchLocation { x: 0.2, y: 0.3 };
        assert_eq!(to_pitch_plane(&point, Some(TeamSide::Away)), (0.8, 0.3));
    }
}
