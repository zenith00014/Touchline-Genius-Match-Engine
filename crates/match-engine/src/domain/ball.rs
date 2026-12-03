//! Validated, database-independent snapshot of the football's state.
//!
//! Horizontal coordinates use metres on a 105 m × 68 m pitch: x increases
//! from the left goal line to the right goal line and y increases from the
//! lower touchline to the upper touchline. Height is measured vertically in
//! metres above the pitch. Velocity components are metres per second in the
//! corresponding positive coordinate directions. No speed cap is imposed:
//! this module validates finiteness but does not simulate or constrain physics.
//!
//! A ball may be at most 30 m above the pitch. This generous sanity ceiling
//! rejects corrupt snapshots; it is not a physical trajectory limit. Pitch and
//! height boundaries are inclusive. A stationary ball is on the ground with zero velocity; a rolling
//! ball is on the ground with zero vertical velocity and non-zero horizontal
//! velocity; an airborne ball has strictly positive height. Airborne velocity
//! may be zero (for example, a snapshot at an apex is not inferred from motion).

use crate::domain::event::Coordinates;
use crate::domain::model::{PlayerId, TeamId};
use std::error::Error;
use std::fmt;

pub use crate::domain::pitch::{PITCH_LENGTH_METERS, PITCH_WIDTH_METERS};
pub const MAX_BALL_HEIGHT_METERS: f32 = 30.0;

/// A 3D ball position. x/y are pitch coordinates in metres; z is height in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallPosition {
    pub coordinates: Coordinates,
    pub height_meters: f32,
}

impl BallPosition {
    pub const fn new(x_meters: f32, y_meters: f32, height_meters: f32) -> Self {
        Self {
            coordinates: Coordinates { x_meters, y_meters },
            height_meters,
        }
    }

    pub fn validate(&self) -> Result<(), BallStateError> {
        let x = self.coordinates.x_meters;
        let y = self.coordinates.y_meters;
        if !x.is_finite()
            || !y.is_finite()
            || !(0.0..=PITCH_LENGTH_METERS).contains(&x)
            || !(0.0..=PITCH_WIDTH_METERS).contains(&y)
        {
            return Err(BallStateError::InvalidCoordinates);
        }
        if !self.height_meters.is_finite()
            || !(0.0..=MAX_BALL_HEIGHT_METERS).contains(&self.height_meters)
        {
            return Err(BallStateError::InvalidHeight);
        }
        Ok(())
    }
}

/// 3D velocity in metres per second. Positive x/y follow pitch coordinates;
/// positive z is upward. Negative components are valid and indicate opposite
/// directions. Components must be finite; this model imposes no speed limit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallVelocity {
    pub x_meters_per_second: f32,
    pub y_meters_per_second: f32,
    pub z_meters_per_second: f32,
}

impl BallVelocity {
    pub const ZERO: Self = Self {
        x_meters_per_second: 0.0,
        y_meters_per_second: 0.0,
        z_meters_per_second: 0.0,
    };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            x_meters_per_second: x,
            y_meters_per_second: y,
            z_meters_per_second: z,
        }
    }

    pub fn validate(&self) -> Result<(), BallStateError> {
        if self.x_meters_per_second.is_finite()
            && self.y_meters_per_second.is_finite()
            && self.z_meters_per_second.is_finite()
        {
            Ok(())
        } else {
            Err(BallStateError::InvalidVelocity)
        }
    }

    fn is_zero(self) -> bool {
        self.x_meters_per_second == 0.0
            && self.y_meters_per_second == 0.0
            && self.z_meters_per_second == 0.0
    }

    fn has_horizontal_motion(self) -> bool {
        self.x_meters_per_second != 0.0 || self.y_meters_per_second != 0.0
    }
}

/// Mutually exclusive movement classification; no physics is inferred.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BallMovementState {
    Stationary,
    Rolling,
    Airborne,
}

/// The team and player responsible for the most recent touch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BallLastTouch {
    pub team_id: TeamId,
    pub player_id: PlayerId,
}

/// Validation failures returned by ball construction and updates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BallStateError {
    InvalidCoordinates,
    InvalidHeight,
    InvalidVelocity,
    InconsistentMovementState,
    InconsistentLastTouch,
}

impl fmt::Display for BallStateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidCoordinates => "ball coordinates must be finite and within the pitch",
            Self::InvalidHeight => "ball height must be finite and between 0 and 30 metres",
            Self::InvalidVelocity => "ball velocity components must be finite",
            Self::InconsistentMovementState => {
                "position, velocity, and movement state are inconsistent"
            }
            Self::InconsistentLastTouch => {
                "last-touch team and player must both be present or both absent"
            }
        };
        f.write_str(message)
    }
}

impl Error for BallStateError {}

/// A validated ball snapshot. Fields are private so callers cannot bypass
/// invariants; use the constructor, accessors, and atomic update methods.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallState {
    position: BallPosition,
    velocity: BallVelocity,
    movement_state: BallMovementState,
    last_touch: Option<BallLastTouch>,
}

impl BallState {
    /// Creates a validated snapshot. Team/player attribution must be paired.
    pub fn new(
        position: BallPosition,
        velocity: BallVelocity,
        movement_state: BallMovementState,
        last_touch_team: Option<TeamId>,
        last_touch_player: Option<PlayerId>,
    ) -> Result<Self, BallStateError> {
        let last_touch = match (last_touch_team, last_touch_player) {
            (Some(team_id), Some(player_id)) => Some(BallLastTouch { team_id, player_id }),
            (None, None) => None,
            _ => return Err(BallStateError::InconsistentLastTouch),
        };
        let candidate = Self {
            position,
            velocity,
            movement_state,
            last_touch,
        };
        candidate.validate()?;
        Ok(candidate)
    }

    /// Revalidates every invariant, including state/position/velocity consistency.
    pub fn validate(&self) -> Result<(), BallStateError> {
        self.position.validate()?;
        self.velocity.validate()?;
        match self.movement_state {
            BallMovementState::Stationary => {
                if self.position.height_meters != 0.0 || !self.velocity.is_zero() {
                    return Err(BallStateError::InconsistentMovementState);
                }
            }
            BallMovementState::Rolling => {
                if self.position.height_meters != 0.0
                    || self.velocity.z_meters_per_second != 0.0
                    || !self.velocity.has_horizontal_motion()
                {
                    return Err(BallStateError::InconsistentMovementState);
                }
            }
            BallMovementState::Airborne => {
                if self.position.height_meters <= 0.0 {
                    return Err(BallStateError::InconsistentMovementState);
                }
            }
        }
        Ok(())
    }

    pub const fn position(&self) -> BallPosition {
        self.position
    }

    pub const fn velocity(&self) -> BallVelocity {
        self.velocity
    }

    pub const fn movement_state(&self) -> BallMovementState {
        self.movement_state
    }

    pub const fn last_touch(&self) -> Option<BallLastTouch> {
        self.last_touch
    }

    /// Atomically replaces position if it remains consistent with current motion.
    pub fn update_position(&mut self, position: BallPosition) -> Result<(), BallStateError> {
        let mut candidate = *self;
        candidate.position = position;
        candidate.validate()?;
        *self = candidate;
        Ok(())
    }

    /// Atomically replaces velocity if it remains consistent with current state.
    pub fn update_velocity(&mut self, velocity: BallVelocity) -> Result<(), BallStateError> {
        let mut candidate = *self;
        candidate.velocity = velocity;
        candidate.validate()?;
        *self = candidate;
        Ok(())
    }

    /// Atomically changes movement classification if the complete snapshot remains valid.
    pub fn update_movement_state(
        &mut self,
        movement_state: BallMovementState,
    ) -> Result<(), BallStateError> {
        let mut candidate = *self;
        candidate.movement_state = movement_state;
        candidate.validate()?;
        *self = candidate;
        Ok(())
    }

    /// Atomically updates the optional team/player attribution.
    pub fn update_last_touch(
        &mut self,
        team_id: Option<TeamId>,
        player_id: Option<PlayerId>,
    ) -> Result<(), BallStateError> {
        let last_touch = match (team_id, player_id) {
            (Some(team_id), Some(player_id)) => Some(BallLastTouch { team_id, player_id }),
            (None, None) => None,
            _ => return Err(BallStateError::InconsistentLastTouch),
        };
        self.last_touch = last_touch;
        Ok(())
    }

    /// Replaces all snapshot fields as one transaction. On any error, self is unchanged.
    pub fn update(
        &mut self,
        position: BallPosition,
        velocity: BallVelocity,
        movement_state: BallMovementState,
        last_touch_team: Option<TeamId>,
        last_touch_player: Option<PlayerId>,
    ) -> Result<(), BallStateError> {
        let last_touch = match (last_touch_team, last_touch_player) {
            (Some(team_id), Some(player_id)) => Some(BallLastTouch { team_id, player_id }),
            (None, None) => None,
            _ => return Err(BallStateError::InconsistentLastTouch),
        };
        let candidate = Self {
            position,
            velocity,
            movement_state,
            last_touch,
        };
        candidate.validate()?;
        *self = candidate;
        Ok(())
    }
}
