//! Database-independent football match domain and simulation foundation.

pub mod analytics;
pub mod domain;
pub mod simulation;

pub use analytics::statistics::TeamStatistics;
pub use domain::event::{Coordinates, EventType, MatchEvent, MatchPeriod};
pub use domain::model::{
    Formation, Mentality, PassingStyle, Player, PlayerAttributes, PlayerId, PlayerPosition,
    PressingIntensity, Tactics, Team, TeamId,
};
pub use simulation::engine::MatchEngine;
pub use simulation::runtime::{MatchRuntimeState, RuntimeStateError};
pub use simulation::session::{MatchClock, MatchScore, MatchSession, MatchStatus, SessionError};
