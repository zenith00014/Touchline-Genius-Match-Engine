//! Match-local aggregate state connecting the domain models.
//!
//! The runtime owns the current ball snapshot, possession tracker, and player
//! match states for the active match roster. It creates initial player
//! positions from each team's tactics and validates cross-component ownership
//! invariants. Action resolvers remain pure calculations; applying their
//! results is the responsibility of the match coordinator.

use std::collections::HashSet;
use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::domain::ball::{
    BallMovementState, BallPosition, BallState, BallStateError, BallVelocity,
};
use crate::domain::model::{PlayerId, Team, TeamId};
use crate::domain::pitch::{PITCH_LENGTH_METERS, PITCH_WIDTH_METERS};
use crate::domain::player_state::{PlayerMatchState, PlayerMatchStatus, PlayerStateError};
use crate::domain::possession::{Possession, PossessionPhase};
use crate::simulation::positioning::{
    generate_target_positions, AttackingDirection, PositioningError, TacticalPhase,
};

/// An invalid aggregate match-state operation or cross-component invariant.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RuntimeStateError(pub String);

impl Display for RuntimeStateError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for RuntimeStateError {}

/// Mutable state owned by one match session.
///
/// The roster maps every player ID to its team so ball touches and possession
/// controllers can be checked across modules. Player states include the
/// starting elevens initially and retain substituted players for history and
/// attribution. A substitute is added only when a validated substitution is
/// applied.
#[derive(Clone, Debug)]
pub struct MatchRuntimeState {
    home_team_id: TeamId,
    away_team_id: TeamId,
    roster: Vec<(TeamId, PlayerId)>,
    ball: BallState,
    possession: Possession,
    players: Vec<PlayerMatchState>,
}

impl MatchRuntimeState {
    /// Build a neutral kickoff state using each team's defensive tactical shape.
    ///
    /// Home attacks left-to-right and away attacks right-to-left. The ball
    /// starts at the pitch centre with no controller or last-touch attribution.
    pub fn new(home: &Team, away: &Team) -> Result<Self, RuntimeStateError> {
        home.validate().map_err(RuntimeStateError)?;
        away.validate().map_err(RuntimeStateError)?;
        if home.id == away.id {
            return Err(RuntimeStateError(
                "home and away teams must have different ids".to_owned(),
            ));
        }

        let mut roster = Vec::with_capacity(home.squad.len() + away.squad.len());
        let mut player_ids = HashSet::with_capacity(roster.capacity());
        for team in [home, away] {
            for player in &team.squad {
                if !player_ids.insert(player.id) {
                    return Err(RuntimeStateError(format!(
                        "player id {} is duplicated across the match squads",
                        player.id.0
                    )));
                }
                roster.push((team.id, player.id));
            }
        }
        roster.sort_by_key(|(team_id, player_id)| (team_id.0, player_id.0));

        let home_targets = generate_target_positions(
            home,
            TacticalPhase::Defensive,
            AttackingDirection::LeftToRight,
        )
        .map_err(positioning_error)?;
        let away_targets = generate_target_positions(
            away,
            TacticalPhase::Defensive,
            AttackingDirection::RightToLeft,
        )
        .map_err(positioning_error)?;

        let mut players = Vec::with_capacity(22);
        append_starting_states(home, home_targets, &mut players)?;
        append_starting_states(away, away_targets, &mut players)?;
        players.sort_by_key(|state| state.player_id().0);

        let ball = BallState::new(
            BallPosition::new(PITCH_LENGTH_METERS / 2.0, PITCH_WIDTH_METERS / 2.0, 0.0),
            BallVelocity::ZERO,
            BallMovementState::Stationary,
            None,
            None,
        )
        .map_err(ball_error)?;

        let state = Self {
            home_team_id: home.id,
            away_team_id: away.id,
            roster,
            ball,
            possession: Possession::new(),
            players,
        };
        state.validate(home, away)?;
        Ok(state)
    }

    pub fn home_team_id(&self) -> TeamId {
        self.home_team_id
    }

    pub fn away_team_id(&self) -> TeamId {
        self.away_team_id
    }

    pub fn ball(&self) -> &BallState {
        &self.ball
    }

    /// Mutable access is restricted to BallState's validated atomic update API.
    pub fn ball_mut(&mut self) -> &mut BallState {
        &mut self.ball
    }

    pub fn possession(&self) -> &Possession {
        &self.possession
    }

    pub fn players(&self) -> &[PlayerMatchState] {
        &self.players
    }

    pub fn player_state(&self, player_id: PlayerId) -> Option<&PlayerMatchState> {
        self.players
            .iter()
            .find(|state| state.player_id() == player_id)
    }

    /// Mutable access is restricted to PlayerMatchState's validated update API.
    pub fn player_state_mut(&mut self, player_id: PlayerId) -> Option<&mut PlayerMatchState> {
        self.players
            .iter_mut()
            .find(|state| state.player_id() == player_id)
    }

    /// Set possession only when a proposed controller is an active match player.
    pub fn set_possession(
        &mut self,
        phase: PossessionPhase,
        team_id: Option<TeamId>,
        player_id: Option<PlayerId>,
        home: &Team,
        away: &Team,
    ) -> Result<(), RuntimeStateError> {
        if phase == PossessionPhase::Controlled {
            let team_id = team_id.ok_or_else(|| {
                RuntimeStateError("controlled possession requires a team".to_owned())
            })?;
            let player_id = player_id.ok_or_else(|| {
                RuntimeStateError("controlled possession requires a player".to_owned())
            })?;
            if self.player_team(player_id) != Some(team_id) {
                return Err(RuntimeStateError(
                    "possession controller does not belong to the controlling team".to_owned(),
                ));
            }
            let player = self.player_state(player_id).ok_or_else(|| {
                RuntimeStateError("possession controller has no runtime player state".to_owned())
            })?;
            if !player.is_on_pitch() {
                return Err(RuntimeStateError(
                    "possession controller must be on the pitch".to_owned(),
                ));
            }
        }

        let previous = self.possession.clone();
        let teams = [home.clone(), away.clone()];
        self.possession
            .set_state(phase, team_id, player_id, &teams)
            .map_err(RuntimeStateError)?;
        if let Err(error) = self.validate(home, away) {
            self.possession = previous;
            return Err(error);
        }
        Ok(())
    }

    /// Replace one active player with a registered squad member.
    ///
    /// The incoming player's position is supplied by the caller because the
    /// substitution event/tactical coordinator owns the intended entry point.
    /// A current possession controller cannot be substituted until possession
    /// has first been resolved or transferred.
    pub fn substitute_player(
        &mut self,
        team: &Team,
        outgoing_player_id: PlayerId,
        incoming_player_id: PlayerId,
        incoming_position: crate::domain::event::Coordinates,
        home: &Team,
        away: &Team,
    ) -> Result<(), RuntimeStateError> {
        if home.id != self.home_team_id
            || away.id != self.away_team_id
            || (team.id == home.id && team != home)
            || (team.id == away.id && team != away)
            || (team.id != self.home_team_id && team.id != self.away_team_id)
        {
            return Err(RuntimeStateError(
                "substitution team must match the current match roster".to_owned(),
            ));
        }
        if !self.roster.contains(&(team.id, outgoing_player_id))
            || !self.roster.contains(&(team.id, incoming_player_id))
        {
            return Err(RuntimeStateError(
                "both substitution players must belong to the selected team".to_owned(),
            ));
        }
        if self.possession.controlling_player_id() == Some(outgoing_player_id) {
            return Err(RuntimeStateError(
                "resolve or transfer possession before substituting its controller".to_owned(),
            ));
        }

        let outgoing_index = self
            .players
            .iter()
            .position(|state| state.player_id() == outgoing_player_id)
            .ok_or_else(|| RuntimeStateError("outgoing player has no runtime state".to_owned()))?;
        if !self.players[outgoing_index].is_on_pitch() {
            return Err(RuntimeStateError(
                "outgoing player must be on the pitch".to_owned(),
            ));
        }
        if self.player_state(incoming_player_id).is_some() {
            return Err(RuntimeStateError(
                "incoming player already has a runtime state".to_owned(),
            ));
        }

        let incoming_player = team
            .squad
            .iter()
            .find(|player| player.id == incoming_player_id)
            .ok_or_else(|| RuntimeStateError("incoming player is not in the squad".to_owned()))?;
        let incoming_state = PlayerMatchState::from_player(incoming_player, incoming_position)
            .map_err(player_state_error)?;

        let previous_players = self.players.clone();
        let mut updated_players = self.players.clone();
        updated_players[outgoing_index]
            .set_status(PlayerMatchStatus::Substituted)
            .map_err(player_state_error)?;
        updated_players.push(incoming_state);
        updated_players.sort_by_key(|state| state.player_id().0);
        self.players = updated_players;

        if let Err(error) = self.validate(home, away) {
            self.players = previous_players;
            return Err(error);
        }
        Ok(())
    }

    /// Checks the ball, possession, player states, and their shared roster identity.
    pub fn validate(&self, home: &Team, away: &Team) -> Result<(), RuntimeStateError> {
        if home.id != self.home_team_id || away.id != self.away_team_id {
            return Err(RuntimeStateError(
                "runtime state was validated against different home/away teams".to_owned(),
            ));
        }
        home.validate().map_err(RuntimeStateError)?;
        away.validate().map_err(RuntimeStateError)?;

        let mut expected_roster = Vec::with_capacity(home.squad.len() + away.squad.len());
        let mut roster_ids = HashSet::with_capacity(expected_roster.capacity());
        for team in [home, away] {
            for player in &team.squad {
                if !roster_ids.insert(player.id) {
                    return Err(RuntimeStateError(format!(
                        "player id {} is duplicated across the match squads",
                        player.id.0
                    )));
                }
                expected_roster.push((team.id, player.id));
            }
        }
        expected_roster.sort_by_key(|(team_id, player_id)| (team_id.0, player_id.0));
        if expected_roster != self.roster {
            return Err(RuntimeStateError(
                "match roster identity changed after runtime initialization".to_owned(),
            ));
        }

        self.ball.validate().map_err(ball_error)?;
        let teams = [home.clone(), away.clone()];
        self.possession
            .validate(&teams)
            .map_err(RuntimeStateError)?;

        let mut runtime_ids = HashSet::with_capacity(self.players.len());
        for state in &self.players {
            state.validate().map_err(player_state_error)?;
            if !runtime_ids.insert(state.player_id()) {
                return Err(RuntimeStateError(format!(
                    "player {} has duplicate runtime states",
                    state.player_id().0
                )));
            }
            if self.player_team(state.player_id()).is_none() {
                return Err(RuntimeStateError(format!(
                    "runtime player {} is outside the match roster",
                    state.player_id().0
                )));
            }
        }

        if let Some(last_touch) = self.ball.last_touch() {
            if self.player_team(last_touch.player_id) != Some(last_touch.team_id)
                || !runtime_ids.contains(&last_touch.player_id)
            {
                return Err(RuntimeStateError(
                    "ball last-touch attribution does not match a represented match player"
                        .to_owned(),
                ));
            }
        }

        if self.possession.phase() == PossessionPhase::Controlled {
            let player_id = self.possession.controlling_player_id().ok_or_else(|| {
                RuntimeStateError("controlled possession has no player".to_owned())
            })?;
            let team_id = self
                .possession
                .current_team_id()
                .ok_or_else(|| RuntimeStateError("controlled possession has no team".to_owned()))?;
            let player = self.player_state(player_id).ok_or_else(|| {
                RuntimeStateError("possession controller has no runtime player state".to_owned())
            })?;
            if self.player_team(player_id) != Some(team_id) || !player.is_on_pitch() {
                return Err(RuntimeStateError(
                    "possession controller must belong to its team and remain on the pitch"
                        .to_owned(),
                ));
            }
        }

        Ok(())
    }

    pub(crate) fn advance_time(&mut self, seconds: u64) -> Result<(), RuntimeStateError> {
        self.possession
            .advance_time(seconds)
            .map_err(RuntimeStateError)
    }

    fn player_team(&self, player_id: PlayerId) -> Option<TeamId> {
        self.roster
            .iter()
            .find_map(|(team_id, id)| (*id == player_id).then_some(*team_id))
    }
}

fn append_starting_states(
    team: &Team,
    targets: Vec<crate::simulation::positioning::TargetPosition>,
    players: &mut Vec<PlayerMatchState>,
) -> Result<(), RuntimeStateError> {
    for target in targets {
        let player = team
            .squad
            .iter()
            .find(|player| player.id == target.player_id)
            .ok_or_else(|| {
                RuntimeStateError("tactical target references an unknown player".to_owned())
            })?;
        players.push(
            PlayerMatchState::from_player(player, target.position).map_err(player_state_error)?,
        );
    }
    Ok(())
}

fn positioning_error(error: PositioningError) -> RuntimeStateError {
    RuntimeStateError(error.to_string())
}

fn player_state_error(error: PlayerStateError) -> RuntimeStateError {
    RuntimeStateError(error.to_string())
}

fn ball_error(error: BallStateError) -> RuntimeStateError {
    RuntimeStateError(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::{
        Formation, Mentality, PassingStyle, Player, PlayerAttributes, PlayerPosition,
        PressingIntensity, Tactics,
    };

    fn sample_team(id: TeamId, offset: u16, name: &str) -> Team {
        let positions = [
            PlayerPosition::Goalkeeper,
            PlayerPosition::CentreBack,
            PlayerPosition::FullBack,
            PlayerPosition::CentreBack,
            PlayerPosition::FullBack,
            PlayerPosition::DefensiveMidfielder,
            PlayerPosition::CentralMidfielder,
            PlayerPosition::CentralMidfielder,
            PlayerPosition::Winger,
            PlayerPosition::Striker,
            PlayerPosition::Winger,
            PlayerPosition::Striker,
        ];
        let squad: Vec<Player> = positions
            .iter()
            .enumerate()
            .map(|(index, position)| Player {
                id: PlayerId(offset + index as u16 + 1),
                name: format!("{name} Player {}", index + 1),
                shirt_number: index as u8 + 1,
                position: *position,
                attributes: PlayerAttributes::default(),
                condition: 100,
            })
            .collect();
        let starting_xi = squad.iter().take(11).map(|player| player.id).collect();
        Team {
            id,
            name: name.to_owned(),
            squad,
            starting_xi,
            tactics: Tactics {
                formation: Formation {
                    defenders: 4,
                    midfielders: 3,
                    forwards: 3,
                },
                mentality: Mentality::Balanced,
                passing_style: PassingStyle::Mixed,
                pressing: PressingIntensity::Medium,
                tempo: 10,
                width: 10,
                defensive_line: 10,
            },
        }
    }

    #[test]
    fn initializes_ball_possession_and_both_starting_elevens() {
        let home = sample_team(TeamId(1), 0, "Home");
        let away = sample_team(TeamId(2), 100, "Away");
        let state = MatchRuntimeState::new(&home, &away).unwrap();

        assert_eq!(state.players().len(), 22);
        assert_eq!(state.ball().position().coordinates.x_meters, 52.5);
        assert_eq!(state.ball().position().coordinates.y_meters, 34.0);
        assert_eq!(state.ball().movement_state(), BallMovementState::Stationary);
        assert_eq!(state.possession().phase(), PossessionPhase::None);
        assert!(state.players().iter().all(PlayerMatchState::is_on_pitch));
        state.validate(&home, &away).unwrap();
    }

    #[test]
    fn home_and_away_tactical_positions_mirror_across_pitch_length() {
        let home = sample_team(TeamId(1), 0, "Home");
        let away = sample_team(TeamId(2), 100, "Away");
        let state = MatchRuntimeState::new(&home, &away).unwrap();

        for home_player in &home.starting_xi {
            let home_position = state.player_state(*home_player).unwrap().position();
            let away_player = PlayerId(home_player.0 + 100);
            let away_position = state.player_state(away_player).unwrap().position();
            assert!(
                (home_position.x_meters + away_position.x_meters - PITCH_LENGTH_METERS).abs()
                    < 0.001
            );
            assert!((home_position.y_meters - away_position.y_meters).abs() < 0.001);
        }
    }

    #[test]
    fn rejects_duplicate_player_ids_across_teams() {
        let home = sample_team(TeamId(1), 0, "Home");
        let mut away = sample_team(TeamId(2), 100, "Away");
        away.squad[0].id = home.squad[0].id;
        away.starting_xi[0] = home.squad[0].id;

        assert!(MatchRuntimeState::new(&home, &away).is_err());
    }

    #[test]
    fn controlled_possession_requires_a_runtime_player_on_pitch() {
        let home = sample_team(TeamId(1), 0, "Home");
        let away = sample_team(TeamId(2), 100, "Away");
        let mut state = MatchRuntimeState::new(&home, &away).unwrap();
        let controller = home.starting_xi[0];

        state
            .set_possession(
                PossessionPhase::Controlled,
                Some(home.id),
                Some(controller),
                &home,
                &away,
            )
            .unwrap();
        state
            .player_state_mut(controller)
            .unwrap()
            .set_status(PlayerMatchStatus::Substituted)
            .unwrap();

        assert!(state.validate(&home, &away).is_err());
    }

    #[test]
    fn substitution_replaces_active_state_and_preserves_roster_identity() {
        let home = sample_team(TeamId(1), 0, "Home");
        let away = sample_team(TeamId(2), 100, "Away");
        let mut state = MatchRuntimeState::new(&home, &away).unwrap();
        let outgoing = home.starting_xi[0];
        let incoming = home.squad[11].id;
        let position = state.player_state(outgoing).unwrap().position();

        state
            .substitute_player(&home, outgoing, incoming, position, &home, &away)
            .unwrap();

        assert_eq!(
            state.player_state(outgoing).unwrap().status(),
            PlayerMatchStatus::Substituted
        );
        assert!(state.player_state(incoming).unwrap().is_on_pitch());
        state.validate(&home, &away).unwrap();
    }

    #[test]
    fn substitution_rejects_a_stale_or_altered_team_value() {
        let home = sample_team(TeamId(1), 0, "Home");
        let away = sample_team(TeamId(2), 100, "Away");
        let mut stale_home = home.clone();
        stale_home.squad[11].condition = 50;
        let mut state = MatchRuntimeState::new(&home, &away).unwrap();
        let outgoing = home.starting_xi[0];
        let incoming = home.squad[11].id;
        let position = state.player_state(outgoing).unwrap().position();

        assert!(
            state.substitute_player(
                &stale_home,
                outgoing,
                incoming,
                position,
                &home,
                &away,
            ).is_err()
        );
        assert!(state.player_state(incoming).is_none());
        assert!(state.player_state(outgoing).unwrap().is_on_pitch());
    }

    #[test]
    fn substitution_cannot_remove_the_current_controller() {
        let home = sample_team(TeamId(1), 0, "Home");
        let away = sample_team(TeamId(2), 100, "Away");
        let mut state = MatchRuntimeState::new(&home, &away).unwrap();
        let outgoing = home.starting_xi[0];

        state
            .set_possession(
                PossessionPhase::Controlled,
                Some(home.id),
                Some(outgoing),
                &home,
                &away,
            )
            .unwrap();

        assert!(state
            .substitute_player(
                &home,
                outgoing,
                home.squad[11].id,
                state.player_state(outgoing).unwrap().position(),
                &home,
                &away,
            )
            .is_err());
        assert!(state.player_state(outgoing).unwrap().is_on_pitch());
    }
}
