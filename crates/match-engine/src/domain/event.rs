use crate::domain::model::{PlayerId, TeamId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchPeriod {
    FirstHalf,
    HalfTime,
    SecondHalf,
    FullTime,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventType {
    KickOff,
    Pass,
    Carry,
    Shot,
    Goal,
    Save,
    Tackle,
    Interception,
    Foul,
    Corner,
    Offside,
    Substitution,
    HalfTime,
    FullTime,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coordinates {
    pub x_meters: f32,
    pub y_meters: f32,
}

impl Coordinates {
    pub fn is_on_pitch(&self) -> bool {
        (0.0..=105.0).contains(&self.x_meters)
            && (0.0..=68.0).contains(&self.y_meters)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchEvent {
    pub sequence: u64,
    pub minute: u8,
    pub period: MatchPeriod,
    pub event_type: EventType,
    pub team_id: Option<TeamId>,
    pub player_id: Option<PlayerId>,
    pub related_player_id: Option<PlayerId>,
    pub position: Option<Coordinates>,
    pub target_position: Option<Coordinates>,
    pub detail: Option<String>,
}
