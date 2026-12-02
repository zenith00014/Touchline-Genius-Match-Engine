//! Match-local possession tracking.
//!
//! Durations are measured in elapsed match seconds. A controlled phase requires
//! both a team and a player; contested, loose, and none phases have no controller.

use crate::domain::model::{PlayerId, Team, TeamId};

/// Describes how firmly either team controls the ball.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PossessionPhase {
    /// A player from one team is in control of the ball.
    Controlled,
    /// Players are challenging for the ball and no controller is assigned.
    Contested,
    /// The ball is free and not currently being challenged for.
    Loose,
    /// No possession state has been established.
    #[default]
    None,
}

/// A recorded transition in the possession state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PossessionChange {
    /// Match time, in seconds, when this transition was recorded.
    pub elapsed_match_seconds: u64,
    pub phase_before: PossessionPhase,
    pub phase_after: PossessionPhase,
    pub team_before: Option<TeamId>,
    pub team_after: Option<TeamId>,
    pub player_before: Option<PlayerId>,
    pub player_after: Option<PlayerId>,
}

/// Tracks the current controller and the history of possession transitions.
///
/// Keep this value inside the match runtime. It does not mutate a match session,
/// team, player, or event log.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Possession {
    team_id: Option<TeamId>,
    player_id: Option<PlayerId>,
    phase: PossessionPhase,
    duration_seconds: u64,
    elapsed_match_seconds: u64,
    changes: Vec<PossessionChange>,
    // Owner IDs captured only after set_state validates them against that
    // transition's roster. This preserves historical ownership validity even
    // after a player is removed from the current squad.
    validated_history_owners: Vec<(Option<TeamId>, Option<PlayerId>)>,
}

impl Possession {
    /// Creates a possession tracker with no current controller.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the team currently controlling the ball, if any.
    pub fn current_team_id(&self) -> Option<TeamId> {
        self.team_id
    }

    /// Returns the player currently controlling the ball, if any.
    pub fn controlling_player_id(&self) -> Option<PlayerId> {
        self.player_id
    }

    /// Returns the current possession phase.
    pub fn phase(&self) -> PossessionPhase {
        self.phase
    }

    /// Returns continuous controlled-possession time, in seconds.
    ///
    /// The duration is reset whenever control is lost or changes teams. A
    /// controller change within the same team does not reset team possession.
    pub fn duration_seconds(&self) -> u64 {
        self.duration_seconds
    }

    /// Returns total elapsed match time recorded by this tracker, in seconds.
    pub fn elapsed_match_seconds(&self) -> u64 {
        self.elapsed_match_seconds
    }

    /// Returns possession transitions in chronological order.
    pub fn changes(&self) -> &[PossessionChange] {
        &self.changes
    }

    /// Replaces the current possession state after checking team/player identity.
    ///
    /// A controlled state requires a team and a player who belongs to that
    /// team's current squad. Other phases require both IDs to be absent. The
    /// supplied teams are read-only roster context; no team or player is modified.
    ///
    /// Any phase may transition to any other phase; legality is determined by
    /// the ownership invariants above rather than football-event-specific rules.
    /// Repeating the exact current state is a no-op and does not add history.
    pub fn set_state(
        &mut self,
        phase: PossessionPhase,
        team_id: Option<TeamId>,
        player_id: Option<PlayerId>,
        teams: &[Team],
    ) -> Result<(), String> {
        Self::validate_state(phase, team_id, player_id, teams)?;

        if self.phase == phase && self.team_id == team_id && self.player_id == player_id {
            return Ok(());
        }

        let change = PossessionChange {
            elapsed_match_seconds: self.elapsed_match_seconds,
            phase_before: self.phase,
            phase_after: phase,
            team_before: self.team_id,
            team_after: team_id,
            player_before: self.player_id,
            player_after: player_id,
        };

        // Possession duration follows uninterrupted team control, not the
        // identity of the individual player currently on the ball.
        if phase != PossessionPhase::Controlled || self.team_id != team_id {
            self.duration_seconds = 0;
        }

        self.phase = phase;
        self.team_id = team_id;
        self.player_id = player_id;
        self.changes.push(change);
        self.validated_history_owners.push((team_id, player_id));
        Ok(())
    }

    /// Advances match time by the given number of seconds.
    ///
    /// Only controlled possession accumulates possession duration. Both the
    /// match clock and possession duration use checked arithmetic; on overflow
    /// no state is changed.
    pub fn advance_time(&mut self, seconds: u64) -> Result<(), String> {
        let elapsed_match_seconds = self
            .elapsed_match_seconds
            .checked_add(seconds)
            .ok_or_else(|| "elapsed match time overflowed".to_owned())?;

        let duration_seconds = if self.phase == PossessionPhase::Controlled {
            self.duration_seconds
                .checked_add(seconds)
                .ok_or_else(|| "possession duration overflowed".to_owned())?
        } else {
            self.duration_seconds
        };

        self.elapsed_match_seconds = elapsed_match_seconds;
        self.duration_seconds = duration_seconds;
        Ok(())
    }

    /// Validates the current state against the supplied team rosters and checks
    /// the structural integrity of the recorded history.
    ///
    /// Current controller membership is checked against `teams`. Each
    /// historical after-state retains the owner IDs that were validated when
    /// the transition was recorded, so former controllers need not remain in
    /// the current squad. This permits substitutions and roster maintenance
    /// without rewriting past possession events.
    pub fn validate(&self, teams: &[Team]) -> Result<(), String> {
        Self::validate_state(self.phase, self.team_id, self.player_id, teams)?;

        if self.phase != PossessionPhase::Controlled && self.duration_seconds != 0 {
            return Err("possession duration must be zero without controlled possession".to_owned());
        }

        if self.duration_seconds > self.elapsed_match_seconds {
            return Err("possession duration cannot exceed elapsed match time".to_owned());
        }

        if self.validated_history_owners.len() != self.changes.len() {
            return Err("possession history ownership metadata is incomplete".to_owned());
        }

        for (change, validated_owner) in self
            .changes
            .iter()
            .zip(&self.validated_history_owners)
        {
            if *validated_owner != (change.team_after, change.player_after) {
                return Err("historical owner metadata does not match its transition".to_owned());
            }
            if change.elapsed_match_seconds > self.elapsed_match_seconds {
                return Err(
                    "possession history cannot extend beyond elapsed match time".to_owned(),
                );
            }
            Self::validate_history_state(
                change.phase_before,
                change.team_before,
                change.player_before,
            )
            .map_err(|error| format!("invalid historical before-state: {error}"))?;
            Self::validate_history_state(
                change.phase_after,
                change.team_after,
                change.player_after,
            )
            .map_err(|error| format!("invalid historical after-state: {error}"))?;
        }

        if self
            .changes
            .windows(2)
            .any(|pair| pair[0].elapsed_match_seconds > pair[1].elapsed_match_seconds)
        {
            return Err("possession history must be chronological".to_owned());
        }

        let mut expected_before = (PossessionPhase::None, None, None);
        for change in &self.changes {
            let actual_before = (
                change.phase_before,
                change.team_before,
                change.player_before,
            );
            if actual_before != expected_before {
                return Err("possession history contains a broken state chain".to_owned());
            }
            expected_before = (
                change.phase_after,
                change.team_after,
                change.player_after,
            );
        }

        if expected_before != (self.phase, self.team_id, self.player_id) {
            return Err("possession history does not match the current state".to_owned());
        }

        if self.phase == PossessionPhase::Controlled {
            let reset_time = self
                .changes
                .iter()
                .rev()
                .find(|change| {
                    change.phase_after == PossessionPhase::Controlled
                        && (change.phase_before != PossessionPhase::Controlled
                            || change.team_before != change.team_after)
                })
                .map(|change| change.elapsed_match_seconds)
                .ok_or_else(|| {
                    "controlled possession is missing its history reset transition".to_owned()
                })?;
            let expected_duration = self.elapsed_match_seconds - reset_time;
            if self.duration_seconds != expected_duration {
                return Err(
                    "possession duration does not match uninterrupted team control".to_owned(),
                );
            }
        }

        Ok(())
    }

    fn validate_history_state(
        phase: PossessionPhase,
        team_id: Option<TeamId>,
        player_id: Option<PlayerId>,
    ) -> Result<(), String> {
        match phase {
            PossessionPhase::Controlled => {
                if team_id.is_none() || player_id.is_none() {
                    return Err(
                        "historical controlled possession requires a team and player".to_owned(),
                    );
                }
            }
            PossessionPhase::Contested | PossessionPhase::Loose | PossessionPhase::None => {
                if team_id.is_some() || player_id.is_some() {
                    return Err(
                        "historical non-controlled phases cannot have a team or player".to_owned(),
                    );
                }
            }
        }
        Ok(())
    }

    fn validate_state(
        phase: PossessionPhase,
        team_id: Option<TeamId>,
        player_id: Option<PlayerId>,
        teams: &[Team],
    ) -> Result<(), String> {
        match phase {
            PossessionPhase::Controlled => {
                let team_id =
                    team_id.ok_or_else(|| "controlled possession requires a team".to_owned())?;
                let player_id = player_id.ok_or_else(|| {
                    "controlled possession requires a controlling player".to_owned()
                })?;

                // Scan each supplied squad once. Count matching team IDs and
                // player ownership independently so duplicate IDs cannot pass.
                let mut matching_team_count = 0;
                let mut player_count_in_team = 0;
                let mut player_owner_count = 0;

                for team in teams {
                    let player_count = team
                        .squad
                        .iter()
                        .filter(|player| player.id == player_id)
                        .count();

                    if team.id == team_id {
                        matching_team_count += 1;
                        player_count_in_team = player_count;
                    }
                    if player_count > 0 {
                        player_owner_count += 1;
                    }
                }

                if matching_team_count != 1 {
                    return Err("controlling team must match exactly one supplied team".to_owned());
                }
                if player_count_in_team != 1 || player_owner_count != 1 {
                    return Err("player must belong uniquely to the controlling team".to_owned());
                }
            }
            PossessionPhase::Contested | PossessionPhase::Loose | PossessionPhase::None => {
                if team_id.is_some() || player_id.is_some() {
                    return Err(
                        "non-controlled possession phases cannot have a team or player"
                            .to_owned(),
                    );
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::{Possession, PossessionChange, PossessionPhase};
    use crate::domain::model::{PlayerId, TeamId};

    pub(crate) fn with_history(
        current: (PossessionPhase, Option<TeamId>, Option<PlayerId>),
        elapsed_match_seconds: u64,
        duration_seconds: u64,
        changes: Vec<PossessionChange>,
    ) -> Possession {
        let validated_history_owners = changes
            .iter()
            .map(|change| (change.team_after, change.player_after))
            .collect();
        with_history_and_validated_owners(
            current,
            elapsed_match_seconds,
            duration_seconds,
            changes,
            validated_history_owners,
        )
    }

    pub(crate) fn with_history_and_validated_owners(
        current: (PossessionPhase, Option<TeamId>, Option<PlayerId>),
        elapsed_match_seconds: u64,
        duration_seconds: u64,
        changes: Vec<PossessionChange>,
        validated_history_owners: Vec<(Option<TeamId>, Option<PlayerId>)>,
    ) -> Possession {
        Possession {
            phase: current.0,
            team_id: current.1,
            player_id: current.2,
            elapsed_match_seconds,
            duration_seconds,
            changes,
            validated_history_owners,
        }
    }
}
