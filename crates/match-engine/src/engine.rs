use crate::model::Team;
use crate::session::{MatchSession, MatchSetupError};

/// Entry point for creating isolated match simulations.
pub struct MatchEngine;

impl MatchEngine {
    pub fn create_session(
        match_id: u64,
        home_team: Team,
        away_team: Team,
        seed: u64,
    ) -> Result<MatchSession, MatchSetupError> {
        MatchSession::new(match_id, home_team, away_team, seed)
    }
}
