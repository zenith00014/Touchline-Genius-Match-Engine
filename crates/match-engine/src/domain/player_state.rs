use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::domain::event::Coordinates;
use crate::domain::model::{Player, PlayerId};

/// A two-dimensional, unitless direction vector aligned with the pitch axes.
/// Each component is bounded to `[-1.0, 1.0]`; `(0.0, 0.0)` means stationary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementDirection {
    pub x: f32,
    pub y: f32,
}

impl MovementDirection {
    pub const STATIONARY: Self = Self { x: 0.0, y: 0.0 };

    /// Creates a direction vector. Components must be finite and within `[-1, 1]`.
    pub fn new(x: f32, y: f32) -> Result<Self, PlayerStateError> {
        let direction = Self { x, y };
        if direction.is_valid() {
            Ok(direction)
        } else {
            Err(PlayerStateError::InvalidMovementDirection)
        }
    }

    pub fn is_valid(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && (-1.0..=1.0).contains(&self.x)
            && (-1.0..=1.0).contains(&self.y)
    }
}

impl Default for MovementDirection {
    fn default() -> Self {
        Self::STATIONARY
    }
}

/// Whether the player can currently participate in play.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlayerMatchStatus {
    OnPitch,
    Substituted,
    SentOff,
    Unavailable,
}

/// The player's current match action; this describes state, not an action resolver.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlayerActionState {
    Idle,
    Moving,
    Passing,
    Carrying,
    Shooting,
    Defending,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlayerStateError {
    PositionOutsidePitch,
    InvalidMovementDirection,
    InvalidCondition(u8),
    InvalidYellowCardCount(u8),
    InvalidDisciplinaryState {
        yellow_cards: u8,
        status: PlayerMatchStatus,
    },
    InvalidPlayer(String),
    PlayerNotOnPitch,
    InvalidStatusTransition {
        from: PlayerMatchStatus,
        to: PlayerMatchStatus,
    },
}

impl Display for PlayerStateError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PositionOutsidePitch => {
                formatter.write_str("player position must be inside the pitch")
            }
            Self::InvalidMovementDirection => formatter.write_str(
                "movement direction components must be finite and between -1 and 1",
            ),
            Self::InvalidCondition(condition) => write!(
                formatter,
                "player condition must be between 0 and 100, got {condition}"
            ),
            Self::InvalidYellowCardCount(count) => {
                write!(formatter, "yellow card count cannot exceed two, got {count}")
            }
            Self::InvalidDisciplinaryState {
                yellow_cards,
                status,
            } => write!(
                formatter,
                "a player with two yellow cards must be sent off (got {yellow_cards} cards and status {status:?})"
            ),
            Self::InvalidPlayer(reason) => {
                write!(formatter, "cannot create match state from invalid player: {reason}")
            }
            Self::PlayerNotOnPitch => {
                formatter.write_str("player must be on the pitch to perform this operation")
            }
            Self::InvalidStatusTransition { from, to } => {
                write!(formatter, "invalid player status transition from {from:?} to {to:?}")
            }
        }
    }
}

impl Error for PlayerStateError {}

/// Runtime state for one player in one match.
///
/// Position coordinates are measured in metres on the existing 105m × 68m pitch.
/// Condition is a percentage in the inclusive range `0..=100`.
///
/// Substituted and sent-off players cannot return to the pitch. An unavailable
/// player may return. Any transition away from `OnPitch` clears action and
/// movement. Two yellow cards require `SentOff`; a direct dismissal may have
/// zero or one recorded yellow card.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerMatchState {
    player_id: PlayerId,
    position: Coordinates,
    movement_direction: MovementDirection,
    status: PlayerMatchStatus,
    action: PlayerActionState,
    condition: u8,
    yellow_cards: u8,
}

impl PlayerMatchState {
    /// Creates an on-pitch player state at `position` with the supplied condition percentage.
    pub fn new(
        player_id: PlayerId,
        position: Coordinates,
        condition: u8,
    ) -> Result<Self, PlayerStateError> {
        let state = Self {
            player_id,
            position,
            movement_direction: MovementDirection::STATIONARY,
            status: PlayerMatchStatus::OnPitch,
            action: PlayerActionState::Idle,
            condition,
            yellow_cards: 0,
        };
        state.validate()?;
        Ok(state)
    }

    /// Builds runtime state from an existing player, preserving its match-independent condition.
    pub fn from_player(
        player: &Player,
        position: Coordinates,
    ) -> Result<Self, PlayerStateError> {
        player
            .validate()
            .map_err(PlayerStateError::InvalidPlayer)?;
        Self::new(player.id, position, player.condition)
    }

    pub fn player_id(&self) -> PlayerId {
        self.player_id
    }

    pub fn position(&self) -> Coordinates {
        self.position
    }

    pub fn movement_direction(&self) -> MovementDirection {
        self.movement_direction
    }

    pub fn status(&self) -> PlayerMatchStatus {
        self.status
    }

    pub fn action(&self) -> PlayerActionState {
        self.action
    }

    pub fn condition(&self) -> u8 {
        self.condition
    }

    pub fn yellow_cards(&self) -> u8 {
        self.yellow_cards
    }

    pub fn is_on_pitch(&self) -> bool {
        self.status == PlayerMatchStatus::OnPitch
    }

    /// Checks every invariant currently represented by this state.
    pub fn validate(&self) -> Result<(), PlayerStateError> {
        if !self.position.is_on_pitch() {
            return Err(PlayerStateError::PositionOutsidePitch);
        }
        if !self.movement_direction.is_valid() {
            return Err(PlayerStateError::InvalidMovementDirection);
        }
        if self.condition > 100 {
            return Err(PlayerStateError::InvalidCondition(self.condition));
        }
        if self.yellow_cards > 2 {
            return Err(PlayerStateError::InvalidYellowCardCount(self.yellow_cards));
        }
        if self.yellow_cards == 2 && self.status != PlayerMatchStatus::SentOff {
            return Err(PlayerStateError::InvalidDisciplinaryState {
                yellow_cards: self.yellow_cards,
                status: self.status,
            });
        }
        if !self.is_on_pitch()
            && (self.action != PlayerActionState::Idle
                || self.movement_direction != MovementDirection::STATIONARY)
        {
            return Err(PlayerStateError::PlayerNotOnPitch);
        }
        Ok(())
    }

    /// Updates the player's pitch position in metres.
    pub fn update_position(&mut self, position: Coordinates) -> Result<(), PlayerStateError> {
        self.validate()?;
        self.ensure_on_pitch()?;
        if !position.is_on_pitch() {
            return Err(PlayerStateError::PositionOutsidePitch);
        }
        self.position = position;
        Ok(())
    }

    /// Sets the current direction vector; `(0, 0)` represents no movement.
    pub fn set_movement_direction(
        &mut self,
        direction: MovementDirection,
    ) -> Result<(), PlayerStateError> {
        self.validate()?;
        self.ensure_on_pitch()?;
        if !direction.is_valid() {
            return Err(PlayerStateError::InvalidMovementDirection);
        }
        self.movement_direction = direction;
        Ok(())
    }

    /// Changes the current action while the player is available on the pitch.
    pub fn set_action(&mut self, action: PlayerActionState) -> Result<(), PlayerStateError> {
        self.validate()?;
        self.ensure_on_pitch()?;
        self.action = action;
        Ok(())
    }

    /// Sets condition as a percentage from 0 to 100.
    pub fn set_condition(&mut self, condition: u8) -> Result<(), PlayerStateError> {
        self.validate()?;
        self.ensure_on_pitch()?;
        if condition > 100 {
            return Err(PlayerStateError::InvalidCondition(condition));
        }
        self.condition = condition;
        Ok(())
    }

    /// Applies an allowed availability transition. Leaving the pitch clears active movement/action.
    /// Substituted and sent-off players cannot return; an unavailable player may return to play.
    /// Setting `SentOff` directly represents a red-card dismissal and does not
    /// increment the yellow-card count.
    pub fn set_status(&mut self, status: PlayerMatchStatus) -> Result<(), PlayerStateError> {
        self.validate()?;
        if status == self.status {
            return Ok(());
        }

        let allowed = matches!(
            (self.status, status),
            (
                PlayerMatchStatus::OnPitch,
                PlayerMatchStatus::Substituted
                    | PlayerMatchStatus::SentOff
                    | PlayerMatchStatus::Unavailable
            ) | (PlayerMatchStatus::Unavailable, PlayerMatchStatus::OnPitch)
        );
        if !allowed {
            return Err(PlayerStateError::InvalidStatusTransition {
                from: self.status,
                to: status,
            });
        }

        self.status = status;
        if status != PlayerMatchStatus::OnPitch {
            self.action = PlayerActionState::Idle;
            self.movement_direction = MovementDirection::STATIONARY;
        }
        Ok(())
    }

    /// Records a yellow card. A second yellow automatically dismisses the player.
    pub fn record_yellow_card(&mut self) -> Result<(), PlayerStateError> {
        self.validate()?;
        self.ensure_on_pitch()?;
        let updated_count = self.yellow_cards + 1;
        if updated_count == 2 {
            // Transition while the current one-yellow state is still valid. The
            // transition cannot fail after validation, and the count is assigned
            // only after dismissal cleanup succeeds.
            self.set_status(PlayerMatchStatus::SentOff)?;
        }
        self.yellow_cards = updated_count;
        Ok(())
    }

    fn ensure_on_pitch(&self) -> Result<(), PlayerStateError> {
        if self.is_on_pitch() {
            Ok(())
        } else {
            Err(PlayerStateError::PlayerNotOnPitch)
        }
    }
}

#[cfg(test)]
mod invariant_tests {
    use super::*;

    fn state() -> PlayerMatchState {
        PlayerMatchState::new(
            PlayerId(99),
            Coordinates {
                x_meters: 52.0,
                y_meters: 34.0,
            },
            90,
        )
        .unwrap()
    }

    #[test]
    fn validate_rejects_non_active_state_with_action_or_movement() {
        let mut active_action = state();
        active_action.status = PlayerMatchStatus::Substituted;
        active_action.action = PlayerActionState::Moving;
        assert_eq!(
            active_action.validate(),
            Err(PlayerStateError::PlayerNotOnPitch)
        );

        let mut active_movement = state();
        active_movement.status = PlayerMatchStatus::SentOff;
        active_movement.movement_direction = MovementDirection { x: 1.0, y: 0.0 };
        assert_eq!(
            active_movement.validate(),
            Err(PlayerStateError::PlayerNotOnPitch)
        );

        let mut unavailable_action = state();
        unavailable_action.status = PlayerMatchStatus::Unavailable;
        unavailable_action.action = PlayerActionState::Defending;
        assert_eq!(
            unavailable_action.validate(),
            Err(PlayerStateError::PlayerNotOnPitch)
        );
    }

    #[test]
    fn validate_rejects_invalid_movement_even_when_player_is_active() {
        let mut invalid = state();
        invalid.movement_direction = MovementDirection { x: f32::NAN, y: 0.0 };
        assert_eq!(
            invalid.validate(),
            Err(PlayerStateError::InvalidMovementDirection)
        );
    }

    #[test]
    fn validate_requires_two_yellows_to_be_sent_off() {
        for status in [
            PlayerMatchStatus::OnPitch,
            PlayerMatchStatus::Substituted,
            PlayerMatchStatus::Unavailable,
        ] {
            let mut invalid = state();
            invalid.status = status;
            invalid.yellow_cards = 2;
            assert_eq!(
                invalid.validate(),
                Err(PlayerStateError::InvalidDisciplinaryState {
                    yellow_cards: 2,
                    status,
                })
            );
        }

        let mut dismissed = state();
        dismissed.status = PlayerMatchStatus::SentOff;
        dismissed.yellow_cards = 2;
        assert!(dismissed.validate().is_ok());
    }

    #[test]
    fn validate_rejects_card_counts_above_two() {
        let mut invalid = state();
        invalid.status = PlayerMatchStatus::SentOff;
        invalid.yellow_cards = 3;
        assert_eq!(
            invalid.validate(),
            Err(PlayerStateError::InvalidYellowCardCount(3))
        );
    }

    #[test]
    fn recording_a_card_rejects_corrupt_count_without_overflow_or_mutation() {
        let mut invalid = state();
        invalid.yellow_cards = u8::MAX;
        let before = invalid.clone();
        assert_eq!(
            invalid.record_yellow_card(),
            Err(PlayerStateError::InvalidYellowCardCount(u8::MAX))
        );
        assert_eq!(invalid, before);
    }

    #[test]
    fn validate_rejects_off_pitch_active_actions_and_nonstationary_direction() {
        for status in [
            PlayerMatchStatus::Substituted,
            PlayerMatchStatus::SentOff,
            PlayerMatchStatus::Unavailable,
        ] {
            for action in [
                PlayerActionState::Moving,
                PlayerActionState::Passing,
                PlayerActionState::Carrying,
                PlayerActionState::Shooting,
                PlayerActionState::Defending,
            ] {
                let mut invalid = state();
                invalid.status = status;
                invalid.action = action;
                assert_eq!(
                    invalid.validate(),
                    Err(PlayerStateError::PlayerNotOnPitch),
                    "{status:?} with {action:?}"
                );
            }

            let mut moving = state();
            moving.status = status;
            moving.movement_direction = MovementDirection { x: 0.0, y: -1.0 };
            assert_eq!(
                moving.validate(),
                Err(PlayerStateError::PlayerNotOnPitch),
                "{status:?} with movement"
            );
        }
    }
}
