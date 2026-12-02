//! Database-independent football match domain and simulation foundation.

pub mod engine;
pub mod event;
pub mod model;
pub mod random;
pub mod session;
pub mod statistics;

pub use engine::MatchEngine;
pub use event::{Coordinates, EventType, MatchEvent, MatchPeriod};
pub use model::{
    Formation, Mentality, PassingStyle, Player, PlayerAttributes, PlayerId, PlayerPosition,
    PressingIntensity, Tactics, Team, TeamId,
};
pub use session::{MatchClock, MatchScore, MatchSession, MatchStatus, SessionError};
pub use statistics::TeamStatistics;
