use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::domain::event::{Coordinates, EventType, MatchEvent, MatchPeriod};
use crate::domain::model::{PlayerId, Team, TeamId};
use crate::simulation::random::SplitMix64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchStatus {
    Scheduled,
    Live,
    HalfTime,
    FullTime,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MatchClock {
    pub minute: u8,
    pub period: MatchPeriod,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MatchScore {
    pub home: u8,
    pub away: u8,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct MatchSetupError(pub String);

impl Display for MatchSetupError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for MatchSetupError {}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum SessionError {
    InvalidState(&'static str),
    UnknownTeam,
    PlayerNotInTeam,
    GoalRequiresTeam,
    PositionOutsidePitch,
}

impl Display for SessionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidState(message) => formatter.write_str(message),
            Self::UnknownTeam => formatter.write_str("event refers to a team outside this match"),
            Self::PlayerNotInTeam => {
                formatter.write_str("event player does not belong to the event team")
            }
            Self::GoalRequiresTeam => {
                formatter.write_str("a goal event must identify the scoring team")
            }
            Self::PositionOutsidePitch => {
                formatter.write_str("event coordinates must be inside the pitch")
            }
        }
    }
}

impl Error for SessionError {}

#[derive(Clone, Debug)]
pub struct MatchSession {
    id: u64,
    home_team: Team,
    away_team: Team,
    status: MatchStatus,
    clock: MatchClock,
    score: MatchScore,
    events: Vec<MatchEvent>,
    seed: u64,
    random: SplitMix64,
}

impl MatchSession {
    pub fn new(
        id: u64,
        home_team: Team,
        away_team: Team,
        seed: u64,
    ) -> Result<Self, MatchSetupError> {
        home_team.validate().map_err(MatchSetupError)?;
        away_team.validate().map_err(MatchSetupError)?;
        if home_team.id == away_team.id {
            return Err(MatchSetupError(
                "home and away teams must have different ids".to_owned(),
            ));
        }

        Ok(Self {
            id,
            home_team,
            away_team,
            status: MatchStatus::Scheduled,
            clock: MatchClock {
                minute: 0,
                period: MatchPeriod::FirstHalf,
            },
            score: MatchScore::default(),
            events: Vec::new(),
            seed,
            random: SplitMix64::new(seed),
        })
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn home_team(&self) -> &Team {
        &self.home_team
    }

    pub fn away_team(&self) -> &Team {
        &self.away_team
    }

    pub fn status(&self) -> MatchStatus {
        self.status
    }

    pub fn clock(&self) -> MatchClock {
        self.clock
    }

    pub fn score(&self) -> MatchScore {
        self.score
    }

    pub fn events(&self) -> &[MatchEvent] {
        &self.events
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn next_random_u64(&mut self) -> u64 {
        self.random.next_u64()
    }

    pub fn start(&mut self) -> Result<(), SessionError> {
        if self.status != MatchStatus::Scheduled {
            return Err(SessionError::InvalidState(
                "only a scheduled match can start",
            ));
        }
        self.status = MatchStatus::Live;
        self.clock.period = MatchPeriod::FirstHalf;
        self.record_event(
            EventType::KickOff,
            Some(self.home_team.id),
            None,
            None,
            None,
            None,
        )?;
        Ok(())
    }

    pub fn resume_second_half(&mut self) -> Result<(), SessionError> {
        if self.status != MatchStatus::HalfTime {
            return Err(SessionError::InvalidState(
                "match must be at half-time to resume",
            ));
        }
        self.status = MatchStatus::Live;
        self.clock.period = MatchPeriod::SecondHalf;
        self.record_event(
            EventType::KickOff,
            Some(self.away_team.id),
            None,
            None,
            None,
            None,
        )?;
        Ok(())
    }

    /// Advances the structural match clock. Gameplay actions are added in a
    /// later engine stage; this method currently models the 45/90-minute lifecycle.
    pub fn advance_minute(&mut self) -> Result<(), SessionError> {
        if self.status != MatchStatus::Live {
            return Err(SessionError::InvalidState("only a live match can advance"));
        }

        match self.clock.period {
            MatchPeriod::FirstHalf if self.clock.minute < 45 => {
                self.clock.minute += 1;
                if self.clock.minute == 45 {
                    self.record_event(EventType::HalfTime, None, None, None, None, None)?;
                    self.status = MatchStatus::HalfTime;
                    self.clock.period = MatchPeriod::HalfTime;
                }
            }
            MatchPeriod::SecondHalf if self.clock.minute < 90 => {
                self.clock.minute += 1;
                if self.clock.minute == 90 {
                    self.record_event(EventType::FullTime, None, None, None, None, None)?;
                    self.status = MatchStatus::FullTime;
                    self.clock.period = MatchPeriod::FullTime;
                }
            }
            _ => {
                return Err(SessionError::InvalidState(
                    "match clock cannot advance in this period",
                ))
            }
        }
        Ok(())
    }

    pub fn record_event(
        &mut self,
        event_type: EventType,
        team_id: Option<TeamId>,
        player_id: Option<PlayerId>,
        related_player_id: Option<PlayerId>,
        position: Option<Coordinates>,
        target_position: Option<Coordinates>,
    ) -> Result<u64, SessionError> {
        if self.status != MatchStatus::Live {
            return Err(SessionError::InvalidState(
                "events can only be recorded during live play",
            ));
        }

        if let Some(team_id) = team_id {
            if team_id != self.home_team.id && team_id != self.away_team.id {
                return Err(SessionError::UnknownTeam);
            }
            if let Some(player_id) = player_id {
                if !self.team_contains_player(team_id, player_id) {
                    return Err(SessionError::PlayerNotInTeam);
                }
            }
            if let Some(related_id) = related_player_id {
                if !self.team_contains_player(team_id, related_id) {
                    return Err(SessionError::PlayerNotInTeam);
                }
            }
        } else if player_id.is_some() || related_player_id.is_some() {
            return Err(SessionError::PlayerNotInTeam);
        }

        if event_type == EventType::Goal && team_id.is_none() {
            return Err(SessionError::GoalRequiresTeam);
        }
        if position.is_some_and(|point| !point.is_on_pitch())
            || target_position.is_some_and(|point| !point.is_on_pitch())
        {
            return Err(SessionError::PositionOutsidePitch);
        }

        if event_type == EventType::Goal {
            match team_id {
                Some(id) if id == self.home_team.id => self.score.home += 1,
                Some(id) if id == self.away_team.id => self.score.away += 1,
                _ => return Err(SessionError::UnknownTeam),
            }
        }

        let sequence = self.events.len() as u64 + 1;
        self.events.push(MatchEvent {
            sequence,
            minute: self.clock.minute,
            period: self.clock.period,
            event_type,
            team_id,
            player_id,
            related_player_id,
            position,
            target_position,
            detail: None,
        });
        Ok(sequence)
    }

    fn team_contains_player(&self, team_id: TeamId, player_id: PlayerId) -> bool {
        let team = if team_id == self.home_team.id {
            &self.home_team
        } else if team_id == self.away_team.id {
            &self.away_team
        } else {
            return false;
        };
        team.squad.iter().any(|player| player.id == player_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::{Player, PlayerAttributes, PlayerPosition, Tactics};

    fn sample_team(id: TeamId, offset: u16, name: &str) -> Team {
        let positions = [
            PlayerPosition::Goalkeeper,
            PlayerPosition::FullBack,
            PlayerPosition::CentreBack,
            PlayerPosition::CentreBack,
            PlayerPosition::FullBack,
            PlayerPosition::CentralMidfielder,
            PlayerPosition::DefensiveMidfielder,
            PlayerPosition::CentralMidfielder,
            PlayerPosition::Winger,
            PlayerPosition::Striker,
            PlayerPosition::Winger,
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
        let starting_xi = squad.iter().map(|player| player.id).collect();

        Team {
            id,
            name: name.to_owned(),
            squad,
            starting_xi,
            tactics: Tactics::default(),
        }
    }

    #[test]
    fn match_lifecycle_records_kickoffs_and_periods() {
        let home = sample_team(TeamId(1), 0, "Home");
        let away = sample_team(TeamId(2), 100, "Away");
        let mut session = MatchSession::new(1, home, away, 17).unwrap();

        session.start().unwrap();
        for _ in 0..45 {
            session.advance_minute().unwrap();
        }
        assert_eq!(session.status, MatchStatus::HalfTime);
        assert_eq!(session.clock.minute, 45);

        session.resume_second_half().unwrap();
        for _ in 0..45 {
            session.advance_minute().unwrap();
        }
        assert_eq!(session.status, MatchStatus::FullTime);
        assert_eq!(session.clock.minute, 90);
        assert_eq!(session.events.len(), 4);
        assert_eq!(session.events[0].event_type, EventType::KickOff);
        assert_eq!(session.events[1].event_type, EventType::HalfTime);
        assert_eq!(session.events[2].event_type, EventType::KickOff);
        assert_eq!(session.events[3].event_type, EventType::FullTime);
    }

    #[test]
    fn goal_event_updates_score() {
        let home = sample_team(TeamId(1), 0, "Home");
        let away = sample_team(TeamId(2), 100, "Away");
        let mut session = MatchSession::new(1, home, away, 17).unwrap();
        session.start().unwrap();

        session
            .record_event(
                EventType::Goal,
                Some(TeamId(1)),
                Some(PlayerId(1)),
                None,
                None,
                None,
            )
            .unwrap();

        assert_eq!(session.score, MatchScore { home: 1, away: 0 });
        assert_eq!(session.events[1].sequence, 2);
    }
}
