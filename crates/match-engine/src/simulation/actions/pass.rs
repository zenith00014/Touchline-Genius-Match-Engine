use std::fmt;

use crate::domain::event::Coordinates;
use crate::domain::model::{Player, PlayerId, TeamId};

/// The distance band selected from the straight-line pass length.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PassLength {
    /// A pass of at most 15 metres.
    Short,
    /// A pass longer than 15 metres and at most 30 metres.
    Medium,
    /// A pass longer than 30 metres.
    Long,
}

/// The vertical path used to play the pass.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PassTrajectory {
    Ground,
    Aerial,
}

/// The mutually exclusive outcomes produced by a pass attempt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PassOutcome {
    Completed,
    Intercepted,
}

/// All inputs needed to resolve one pass.
///
/// `pressure` is an aggregate defensive-pressure rating from 0 to 100.
/// `resolution_roll` is a caller-supplied deterministic value from 0 to 99;
/// the resolver does not generate random numbers.
#[derive(Clone, Copy, Debug)]
pub struct PassAttempt<'a> {
    pub team_id: TeamId,
    pub passer: &'a Player,
    pub receiver_id: Option<PlayerId>,
    /// Starting ball position, in metres from the pitch's lower-left corner.
    pub origin: Coordinates,
    /// Intended ball destination, in metres from the pitch's lower-left corner.
    pub target: Coordinates,
    pub trajectory: PassTrajectory,
    /// Aggregate defensive pressure, where 0 is no pressure and 100 is maximum.
    pub pressure: u8,
    /// Explicit probability input in the inclusive range 0..=99.
    pub resolution_roll: u8,
}

/// A validated, deterministic pass-resolution result.
#[derive(Clone, Debug, PartialEq)]
pub struct PassResult {
    pub team_id: TeamId,
    pub passer_id: PlayerId,
    pub receiver_id: Option<PlayerId>,
    pub length: PassLength,
    pub trajectory: PassTrajectory,
    /// Straight-line distance from origin to intended target, in metres.
    pub distance_meters: f32,
    /// Estimated completion chance after attribute and situation modifiers, 0..=100.
    pub accuracy_percent: u8,
    pub outcome: PassOutcome,
    /// The requested target coordinate, regardless of the outcome.
    pub intended_destination: Coordinates,
    /// Completed passes reach the target; intercepted passes stop halfway along the path.
    pub ball_destination: Coordinates,
}

/// Errors returned when a pass attempt contains invalid input.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PassError {
    InvalidPlayer(String),
    NonFiniteOrigin,
    NonFiniteTarget,
    OriginOutsidePitch,
    TargetOutsidePitch,
    ZeroDistance,
    PressureOutOfRange(u8),
    ResolutionRollOutOfRange(u8),
}

impl fmt::Display for PassError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPlayer(reason) => write!(formatter, "invalid passer: {reason}"),
            Self::NonFiniteOrigin => {
                write!(formatter, "pass origin contains a non-finite coordinate")
            }
            Self::NonFiniteTarget => {
                write!(formatter, "pass target contains a non-finite coordinate")
            }
            Self::OriginOutsidePitch => write!(formatter, "pass origin is outside the pitch"),
            Self::TargetOutsidePitch => write!(formatter, "pass target is outside the pitch"),
            Self::ZeroDistance => write!(formatter, "pass origin and target must differ"),
            Self::PressureOutOfRange(value) => {
                write!(formatter, "pressure must be between 0 and 100, got {value}")
            }
            Self::ResolutionRollOutOfRange(value) => {
                write!(
                    formatter,
                    "resolution roll must be between 0 and 99, got {value}"
                )
            }
        }
    }
}

impl std::error::Error for PassError {}

/// Resolve a pass using player attributes, pass distance, trajectory, pressure,
/// and an explicit deterministic roll.
///
/// Coordinates and distances are measured in metres. The pass length bands are
/// short (0-15 m), medium (>15-30 m), and long (>30 m). Aerial passes receive
/// a fixed accuracy penalty because no wind, ball-flight, or receiving contest
/// model is available yet. On an interception, the ball is placed at the
/// geometric midpoint of the pass path because no defender coordinate is an
/// input to this isolated resolver.
pub fn resolve_pass(attempt: PassAttempt<'_>) -> Result<PassResult, PassError> {
    attempt
        .passer
        .validate()
        .map_err(PassError::InvalidPlayer)?;

    if !attempt.origin.x_meters.is_finite() || !attempt.origin.y_meters.is_finite() {
        return Err(PassError::NonFiniteOrigin);
    }
    if !attempt.target.x_meters.is_finite() || !attempt.target.y_meters.is_finite() {
        return Err(PassError::NonFiniteTarget);
    }
    if !attempt.origin.is_on_pitch() {
        return Err(PassError::OriginOutsidePitch);
    }
    if !attempt.target.is_on_pitch() {
        return Err(PassError::TargetOutsidePitch);
    }
    if attempt.pressure > 100 {
        return Err(PassError::PressureOutOfRange(attempt.pressure));
    }
    if attempt.resolution_roll > 99 {
        return Err(PassError::ResolutionRollOutOfRange(attempt.resolution_roll));
    }

    let delta_x = attempt.target.x_meters - attempt.origin.x_meters;
    let delta_y = attempt.target.y_meters - attempt.origin.y_meters;
    let distance_meters = delta_x.hypot(delta_y);
    if distance_meters <= f32::EPSILON {
        return Err(PassError::ZeroDistance);
    }

    let length = if distance_meters <= 15.0 {
        PassLength::Short
    } else if distance_meters <= 30.0 {
        PassLength::Medium
    } else {
        PassLength::Long
    };

    let accuracy_percent =
        calculate_accuracy_percent(attempt.passer, length, attempt.trajectory, attempt.pressure);
    let outcome = if attempt.resolution_roll < accuracy_percent {
        PassOutcome::Completed
    } else {
        PassOutcome::Intercepted
    };

    let ball_destination = match outcome {
        PassOutcome::Completed => attempt.target,
        PassOutcome::Intercepted => Coordinates {
            x_meters: attempt.origin.x_meters + delta_x * 0.5,
            y_meters: attempt.origin.y_meters + delta_y * 0.5,
        },
    };

    Ok(PassResult {
        team_id: attempt.team_id,
        passer_id: attempt.passer.id,
        receiver_id: attempt.receiver_id,
        length,
        trajectory: attempt.trajectory,
        distance_meters,
        accuracy_percent,
        outcome,
        intended_destination: attempt.target,
        ball_destination,
    })
}

/// Estimate pass completion probability as a percentage from 0 to 100.
///
/// Passing contributes 55% of the skill score; technique and vision contribute
/// 15% each, and decisions contribute 15%. Medium and long passes receive
/// distance penalties of 6 and 14 percentage points respectively. Pressure
/// removes up to 25 points linearly, and aerial passes lose 8 points.
fn calculate_accuracy_percent(
    passer: &Player,
    length: PassLength,
    trajectory: PassTrajectory,
    pressure: u8,
) -> u8 {
    let attributes = &passer.attributes;
    let weighted_skill = u32::from(attributes.passing) * 55
        + u32::from(attributes.technique) * 15
        + u32::from(attributes.vision) * 15
        + u32::from(attributes.decisions) * 15;
    let base_accuracy = (weighted_skill * 5 + 50) / 100;

    let distance_penalty = match length {
        PassLength::Short => 0,
        PassLength::Medium => 6,
        PassLength::Long => 14,
    };
    let pressure_penalty = (u32::from(pressure) * 25 + 50) / 100;
    let trajectory_penalty = match trajectory {
        PassTrajectory::Ground => 0,
        PassTrajectory::Aerial => 8,
    };

    base_accuracy
        .saturating_sub(distance_penalty + pressure_penalty + trajectory_penalty)
        .clamp(1, 100) as u8
}
